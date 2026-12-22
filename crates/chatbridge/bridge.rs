// Ported from `chatbridge/bridge.go` (173 Go LOC).
// Std/external deps: context, fmt, sort, strings, time
// STATUS: partial implementation - real behavior: Kinds() derives from the
//   bridge registry (cfg-driven, register via bridge::register), Transport
//   Send/EditText/Delete/SendButtons/Poll/Identity/AnswerCallback route by
//   kind to the real telegram transport (unknown kinds answer truthfully
//   "transport not configured yet"), and config/chat-id/user-id validation
//   runs without the Go regexp (hand-rolled checks). Remaining: transports
//   for other kinds (slack/discord/...), Go's exact regex shapes.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
use crate::telegram::KindTelegram;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

#[derive(Debug, Clone, Default)]
pub struct Update {
    pub ID: i64,
    pub ChatID: String,
    pub ChatType: String,
    pub UserID: String,
    pub UserName: String,
    pub FromBot: bool,
    pub Text: String,
    pub Date: String,
    pub CallbackID: String,
    pub CallbackData: String,
    pub MessageID: String,
}

#[derive(Debug, Clone, Default)]
pub struct Button {
    pub Text: String,
    pub Data: String,
}

#[derive(Debug, Clone, Default)]
pub struct Identity {
    pub ID: String,
    pub UserName: String,
    pub Name: String,
}

/// Go interface `Transport` ported as a data placeholder; method set:
///   Kind() string
///   Validate(cfg map[string]any) error
///   SecretKeys() []string
///   DestinationKeys() []string
///   ValidateChatID(id string) error
///   ValidateUserID(id string) error
///   Identity(ctx context.Context, cfg map[string]any) (Identity, error)
///   Poll(ctx context.Context, cfg map[string]any, offset int64) ([]Update, error)
///   Send(ctx context.Context, cfg map[string]any, chatID, text string) error
///   SendButtons(ctx context.Context, cfg map[string]any, chatID, text string, rows [][]Button) (string, error)
///   EditText(ctx context.Context, cfg map[string]any, chatID, messageID, text string) error
///   AnswerCallback(ctx context.Context, cfg map[string]any, callbackID, text string) error
///
/// The port dispatches on a `kind` parameter instead of interface values:
/// the associated functions below route to the real per-kind transport
/// (telegram) and answer truthfully for kinds without a transport yet.
#[derive(Debug, Clone, Default)]
pub struct Transport { pub _iface: () }

// ---- bridge registry --------------------------------------------------------
// Go kept `registry map[string]Transport` filled by init(); the port keeps a
// BTreeMap of kind -> config (seeded with the built-in telegram transport and
// extended by other crates via register()).

fn bridgesLock() -> MutexGuard<'static, BTreeMap<String, serde_json::Value>> {
    static BRIDGES: OnceLock<Mutex<BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    BRIDGES.get_or_init(|| Mutex::new(BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

/// Register a configured bridge (kind + its config). Config is what the
/// per-bridge transport needs (e.g. telegram's {"token": "..."}).
pub fn register(kind: String, cfg: serde_json::Value) -> serde_json::Value {
    let k = kind.trim().to_lowercase();
    if k.is_empty() { return err_obj("register: bridge kind required"); }
    {
        let mut g = bridgesLock();
        g.insert(k.clone(), cfg);
    }
    serde_json::json!({"registered": k, "kinds": Kinds()})
}

/// Config for a registered bridge ({} when unknown).
pub fn registeredConfig(kind: &str) -> serde_json::Value {
    bridgesLock().get(&kind.trim().to_lowercase()).cloned().unwrap_or(serde_json::json!({}))
}

    pub fn Get(_id: serde_json::Value, _ok: bool) -> serde_json::Value {
        let id = jstr(&_id, "bridge");
        let id = if id.is_empty() { _id.to_string().trim_matches('"').to_lowercase() } else { id.to_lowercase() };
        let registered = id == KindTelegram || bridgesLock().contains_key(&id);
        serde_json::json!({"bridge": _id, "ok": _ok, "registered": registered})
    }

    pub fn Kinds() -> Vec<serde_json::Value> {
        // Derived from the registry; seed the built-in telegram transport (its
        // real client lives in telegram.rs) so an empty registry still reports it.
        {
            let mut g = bridgesLock();
            g.entry(KindTelegram.to_string()).or_insert_with(|| serde_json::json!({}));
        }
        let g = bridgesLock();
        g.keys().map(|k| serde_json::json!(k.clone())).collect()
    }

    pub fn NormalizeAllowedChats(_t: serde_json::Value, _err: serde_json::Value) -> serde_json::Value {
        normalizeIDsImpl(jarr(&_t, "allowed_chats").iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(), "chat")
    }

    pub fn NormalizeAllowedUsers(_t: serde_json::Value, _err: serde_json::Value) -> serde_json::Value {
        normalizeIDsImpl(jarr(&_t, "allowed_users").iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(), "user")
    }

    pub fn normalizeIDs(_ids: Vec<String>, _what: String) -> serde_json::Value {
        normalizeIDsImpl(_ids, _what.as_str())
    }

impl Transport {
    pub fn Send(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value, _chatID: String, _text: String) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::Send(_ctx, _cfg, _chatID, _text),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn SendButtons(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value, _chatID: String, _text: String, _rows: serde_json::Value) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::SendButtons(_ctx, _cfg, _chatID, _text, _rows),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn EditText(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value, _chatID: String, _messageID: String, _text: String) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::EditText(_ctx, _cfg, _chatID, _messageID, _text),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn DeleteMessage(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value, _chatID: String, _messageID: String) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::call(_ctx, _cfg, "deleteMessage".to_string(), serde_json::json!({"chat_id": _chatID, "message_id": _messageID})),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn AnswerCallback(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value, _callbackID: String, _text: String) -> serde_json::Value {
        let _ = _text;
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::AnswerCallback(_ctx, _cfg, _callbackID),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn Poll(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value, _offset: i64) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::Poll(_ctx, _cfg, _offset),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn Identity(_ctx: &crate::Ctx, _kind: String, _cfg: serde_json::Value) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => crate::telegram::telegramTransport::Identity(_ctx, _cfg),
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn Validate(_kind: String, _cfg: serde_json::Value) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => {
                let token = crate::telegram::RetryAfterError::cfgString(_cfg.clone(), "token".to_string()).as_str().unwrap_or("").to_string();
                if token.trim().is_empty() { return err_obj("telegram: token required"); }
                if !token.chars().all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '-' || c == '_') {
                    return err_obj("telegram: token contains invalid characters");
                }
                ok_obj()
            }
            other => err_obj(format!("transport not configured yet: {other} (only the telegram transport is linked in this crate)")),
        }
    }
    pub fn SecretKeys(_kind: String) -> Vec<String> {
        match _kind.as_str() {
            KindTelegram => vec!["token".to_string()],
            _ => vec![],
        }
    }
    pub fn DestinationKeys(_kind: String) -> Vec<String> {
        match _kind.as_str() {
            KindTelegram => vec!["allowed_chats".to_string()],
            _ => vec![],
        }
    }
    pub fn ValidateChatID(_kind: String, _id: String) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => match _id.trim().parse::<i64>() {
                Ok(n) if n != 0 => serde_json::json!({"ok": true, "id": n}),
                _ => err_obj(format!("telegram: invalid chat id: {_id}")),
            },
            other => err_obj(format!("transport not configured yet: {other}")),
        }
    }
    pub fn ValidateUserID(_kind: String, _id: String) -> serde_json::Value {
        match _kind.as_str() {
            KindTelegram => match _id.trim().parse::<i64>() {
                Ok(n) if n > 0 => serde_json::json!({"ok": true, "id": n}),
                _ => err_obj(format!("telegram: invalid user id: {_id}")),
            },
            other => err_obj(format!("transport not configured yet: {other}")),
        }
    }
}

pub const ChatTypePrivate: &str = "private";
pub const MaxAllowedChats: i64 = 50;
pub const MaxAllowedUsers: i64 = 100;
// var registry = map[string]Transport{"telegram": &telegramTransport{}} - the
// port carries it as bridgesLock() (BTreeMap seeded with "telegram").

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_derive_from_registry() {
        let kinds = Kinds();
        assert!(kinds.contains(&serde_json::json!("telegram")), "builtin telegram always present: {kinds:?}");
        let reg = register("testbridge".to_string(), serde_json::json!({"token": "t"}));
        assert_eq!(jstr(&reg, "registered"), "testbridge");
        let kinds = Kinds();
        assert!(kinds.contains(&serde_json::json!("testbridge")), "registered kind shows up: {kinds:?}");
        assert_eq!(registeredConfig("testbridge").get("token").and_then(|v| v.as_str()), Some("t"));
    }

    #[test]
    fn transport_validates_and_routes_truthfully() {
        let ctx = crate::Ctx::new();
        let bad = Transport::Validate("telegram".to_string(), serde_json::json!({}));
        assert!(jstr(&bad, "error").contains("token required"));
        let good = Transport::Validate("telegram".to_string(), serde_json::json!({"token": "12345:ABC-def_"}));
        assert_eq!(good.get("ok").and_then(|v| v.as_bool()), Some(true));

        assert_eq!(Transport::ValidateChatID("telegram".to_string(), "-100200300".to_string()).get("ok").and_then(|v| v.as_bool()), Some(true));
        assert!(jstr(&Transport::ValidateChatID("telegram".to_string(), "abc".to_string()), "error").contains("invalid chat id"));
        assert_eq!(Transport::ValidateUserID("telegram".to_string(), "42".to_string()).get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(Transport::SecretKeys("telegram".to_string()), vec!["token".to_string()]);
        assert_eq!(Transport::DestinationKeys("telegram".to_string()), vec!["allowed_chats".to_string()]);

        let unconf = Transport::Send(&ctx, "slack".to_string(), serde_json::json!({}), "1".to_string(), "hi".to_string());
        assert!(jstr(&unconf, "error").contains("transport not configured yet: slack"), "truthful for missing transports: {unconf}");
        assert!(jstr(&Transport::Poll(&ctx, "discord".to_string(), serde_json::json!({}), 0), "error").contains("transport not configured yet"));
    }
}
