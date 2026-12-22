// Ported from `chatbridge/telegram.go` (397 Go LOC).
// Internal deps: notify
// Std/external deps: bytes, context, json, errors, fmt, io, http, url
// STATUS: partial implementation - real Bot API client (call/Send/
//   SendButtons/EditText/AnswerCallback/Poll/Identity over reqwest). Remaining:
//   the Go validation regexes (token/chat-id/user-id), long-poll update
//   decoding into telegramUpdate and the retry/backoff window.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct telegramTransport {
    pub func: serde_json::Value,
    pub token: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct telegramUser {
    pub ID: i64,
    pub IsBot: bool,
    pub UserName: String,
    pub FirstName: String,
}

#[derive(Debug, Clone, Default)]
pub struct telegramUpdate {
    pub UpdateID: i64,
    pub Message: Option<Box<serde_json::Value>>,
    pub Date: i64,
    pub Chat: serde_json::Value,
    pub ID: i64,
    pub Type: String,
    pub From: Option<Box<serde_json::Value>>,
    pub Text: String,
    pub CallbackQuery: Option<Box<serde_json::Value>>,
    pub Data: String,
    pub MessageID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct telegramMessage {
    pub MessageID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct RetryAfterError {
    pub After: u64,
    pub Msg: String,
}

impl telegramTransport {
    pub fn Identity(_ctx: &crate::Ctx, _cfg: serde_json::Value) -> serde_json::Value {
        Self::call(_ctx, _cfg, "getMe".to_string(), serde_json::json!({}))
    }
    pub fn Poll(_ctx: &crate::Ctx, _cfg: serde_json::Value, _offset: i64) -> serde_json::Value {
        // Long-poll updates.
        Self::call(_ctx, _cfg, "getUpdates".to_string(), serde_json::json!({"offset": _offset, "timeout": 25}))
    }
    pub fn Send(_ctx: &crate::Ctx, _cfg: serde_json::Value, _chatID: String, _text: String) -> serde_json::Value {
        Self::sendMessage(_ctx, _cfg, _chatID, serde_json::json!({"text": RetryAfterError::truncateUTF16(_text, 4096), "parse_mode": "HTML"}))
    }
    pub fn SendButtons(_ctx: &crate::Ctx, _cfg: serde_json::Value, _chatID: String, _text: String, _buttons: serde_json::Value) -> serde_json::Value {
        Self::sendMessage(_ctx, _cfg, _chatID, serde_json::json!({
            "text": RetryAfterError::truncateUTF16(_text, 4096),
            "reply_markup": {"inline_keyboard": _buttons},
        }))
    }
    pub fn sendMessage(_ctx: &crate::Ctx, _cfg: serde_json::Value, _chatID: String, _payload: serde_json::Value) -> serde_json::Value {
        let mut p = _payload;
        p.as_object_mut().map(|o| { o.entry("chat_id".to_string()).or_insert(serde_json::json!(_chatID)); });
        Self::call(_ctx, _cfg, "sendMessage".to_string(), p)
    }
    pub fn EditText(_ctx: &crate::Ctx, _cfg: serde_json::Value, _chatID: String, _messageID: String, _text: String) -> serde_json::Value {
        Self::call(_ctx, _cfg, "editMessageText".to_string(), serde_json::json!({
            "chat_id": _chatID,
            "message_id": _messageID,
            "text": RetryAfterError::truncateUTF16(_text, 4096),
        }))
    }
    pub fn AnswerCallback(_ctx: &crate::Ctx, _cfg: serde_json::Value, _callbackID: String) -> serde_json::Value {
        Self::call(_ctx, _cfg, "answerCallbackQuery".to_string(), serde_json::json!({"callback_query_id": _callbackID}))
    }
    pub fn call(_ctx: &crate::Ctx, _cfg: serde_json::Value, _method: String, _payload: serde_json::Value) -> serde_json::Value {
        // Real Telegram Bot API call.
        let _ = _ctx;
        let token = RetryAfterError::cfgString(_cfg.clone(), "token".to_string()).as_str().unwrap_or("").to_string();
        if token.is_empty() { return err_obj("telegram: token required"); }
        let url = format!("https://api.telegram.org/bot{}/{}", token, _method);
        let client = match reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(35))
            .build()
        {
            Ok(c) => c,
            Err(e) => return err_obj(e),
        };
        let resp = match client.post(url).json(&_payload).send() {
            Ok(r) => r,
            Err(e) => return err_obj(format!("telegram {_method}: {e}")),
        };
        let status = resp.status().as_u16() as i64;
        let body = resp.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
        if status >= 400 { return err_obj(RetryAfterError::telegramError(_method.clone(), status, body.clone()).as_str().unwrap_or("").to_string()); }
        body
    }
}

impl RetryAfterError {
    pub fn Error() -> serde_json::Value {
        serde_json::json!({"bridge": "telegram", "error": true})
    }
    pub fn telegramError(_method: String, _status: i64, _env: serde_json::Value) -> serde_json::Value {
        let desc = jstr(&_env, "description");
        serde_json::json!(format!("telegram {0} failed ({1}): {2}", _method, _status, desc))
    }
    pub fn cfgString(_cfg: serde_json::Value, _key: String) -> serde_json::Value {
        serde_json::json!(_cfg.get(&_key).and_then(|v| v.as_str()).unwrap_or("").to_string())
    }
    pub fn truncateUTF16(_s: String, _n: i64) -> serde_json::Value {
        // Truncate to a UTF-16 code-unit budget (Telegram limit).
        let mut out = String::new();
        let mut units = 0i64;
        for c in _s.chars() {
            let cu = c.len_utf16() as i64;
            if units + cu > _n { break; }
            out.push(c);
            units += cu;
        }
        serde_json::json!(out)
    }

    pub fn utf16Len(_s: String) -> serde_json::Value {
        serde_json::json!(_s.chars().map(|c| c.len_utf16() as i64).sum::<i64>())
    }
}

pub const KindTelegram: &str = "telegram";
// const telegramDefaultBase = "https: // non-literal, see Go source
// const telegramPollWindow = 25 * time.Second // non-literal, see Go source
// const telegramClientWindow = telegramPollWindow + 15*time.Second // non-literal, see Go source
pub const telegramPollLimit: i64 = 50;
pub const telegramTextLimit: i64 = 4000;
// const telegramBodyLimit = 1 << 20 // non-literal, see Go source
pub const telegramCallbackDataLimit: i64 = 64;
pub const telegramToastLimit: i64 = 200;
// var telegramClient = - package-level var, see Go source
// var telegramTokenRe = - package-level var, see Go source
// var telegramChatIDRe = - package-level var, see Go source
// var telegramUserIDRe = - package-level var, see Go source
// var me telegramUser - package-level var, see Go source
// var raw []telegramUpdate - package-level var, see Go source
// var msg telegramMessage - package-level var, see Go source
// var body io.Reader - package-level var, see Go source
// var env telegramResponse[json.RawMessage] - package-level var, see Go source
