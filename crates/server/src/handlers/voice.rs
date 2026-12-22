//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/voice.rs`.
//! `server.voice`: model listing (static inventory) + the SDP signaling
//! relay for realtime voice sessions (`offer` / `answer` / `poll` / `close`).
//!
//! Honesty note: this is the signaling plane only. The relay stores offers
//! and answers keyed by sid and reports the waiting -> answered -> closed
//! state machine (also on the SSE feed as `voice.session` events); the media
//! transport itself (DTLS/SRTP ICE trickle, audio frames) is out of scope —
//! no realtime broker is embedded here and the route no longer pretends
//! otherwise. Two peers that can reach this server exchange SDP through it
//! and complete WebRTC directly between themselves.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const VOICE_GROUP_TAG: &str = "server.experimental";
/// A signaling record lives for this long after creation (TTL 5 min,
/// enforced lazily on read — expired records are pruned on access).
pub const SESSION_TTL_MS: f64 = 5.0 * 60.0 * 1000.0;

// ---- the signaling registry ---------------------------------------------------

/// The lifecycle states of one signaling exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceState {
    /// An offer is stored, no answer yet.
    Waiting,
    /// The peer answered.
    Answered,
    /// Closed by either side (or replaced after expiry).
    Closed,
}

impl VoiceState {
    pub fn as_str(self) -> &'static str {
        match self {
            VoiceState::Waiting => "waiting",
            VoiceState::Answered => "answered",
            VoiceState::Closed => "closed",
        }
    }
}

/// One SDP signaling exchange keyed by sid.
#[derive(Debug, Clone)]
pub struct VoiceSession {
    pub sid: String,
    /// Optional model tag carried through from the offer (metadata only).
    pub model: String,
    pub state: VoiceState,
    /// The SDP offer (stored verbatim; format is the peers' business).
    pub offer: Option<String>,
    /// The SDP answer, present once answered.
    pub answer: Option<String>,
    pub created: f64,
    pub expires: f64,
}

static SESSIONS: OnceLock<Mutex<HashMap<String, VoiceSession>>> = OnceLock::new();

fn sessions() -> &'static Mutex<HashMap<String, VoiceSession>> {
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Pure state-machine step (also exercised by the unit tests): which state
/// follows when `action` lands on `state`. Err = a protocol violation the
/// handler answers with 409.
pub fn transition(state: VoiceState, action: &str) -> Result<VoiceState, String> {
    match (state, action) {
        (VoiceState::Waiting, "answer") => Ok(VoiceState::Answered),
        (VoiceState::Waiting, "close") => Ok(VoiceState::Closed),
        (VoiceState::Answered, "close") => Ok(VoiceState::Closed),
        (VoiceState::Waiting, "offer") | (VoiceState::Answered, "offer") => {
            Err("an offer is already stored for this sid".to_string())
        }
        (VoiceState::Answered, "answer") => {
            Err("this sid is already answered".to_string())
        }
        (VoiceState::Closed, other) => {
            Err(format!("this sid is closed (cannot {other})"))
        }
        (state, _) => Ok(state),
    }
}

fn session_public(session: &VoiceSession) -> J {
    json::o(vec![
        ("sid", json::s(&session.sid)),
        ("state", json::s(session.state.as_str())),
        (
            "model",
            if session.model.is_empty() {
                J::Null
            } else {
                json::s(&session.model)
            },
        ),
        (
            "offer",
            match &session.offer {
                Some(sdp) => json::s(sdp),
                None => J::Null,
            },
        ),
        (
            "answer",
            match &session.answer {
                Some(sdp) => json::s(sdp),
                None => J::Null,
            },
        ),
        ("created", json::n(session.created)),
        ("expires", json::n(session.expires)),
        ("ttlMs", json::n(SESSION_TTL_MS)),
    ])
}

fn data_response(doc: J) -> Response {
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

fn session_not_found(sid: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("VoiceSessionNotFoundError")),
            (
                "message",
                json::s(format!(
                    "voice session not found or expired: {}",
                    sid
                )),
            ),
        ])),
    )
}

fn session_state_error(message: &str) -> Response {
    Response::json(
        409,
        json::to_string(&json::o(vec![
            ("_tag", json::s("VoiceSessionStateError")),
            ("message", json::s(message)),
        ])),
    )
}

/// Publish the state change on the SSE feed so UI subscribers (the pollers
/// are not the only consumers) see the transition; located when the request
/// carries a directory.
fn publish_session(state: &Arc<AppState>, req: &Request, doc: &J) {
    let data = json::o(vec![
        (
            "sid",
            doc.get("sid").cloned().unwrap_or(J::Null),
        ),
        (
            "state",
            doc.get("state").cloned().unwrap_or(J::Null),
        ),
        (
            "model",
            doc.get("model").cloned().unwrap_or(J::Null),
        ),
    ]);
    match req.directory_ref() {
        Some(dir) if !dir.is_empty() => state.publish_located("voice.session", data, &dir),
        _ => state.publish("voice.session", data),
    }
}

// ---- HTTP handler -------------------------------------------------------------

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "voice.models" => {
            let models = json::a(vec![voice_model(
                "gpt-4o-realtime",
                "GPT-4o Realtime",
                "realtime",
                "openai",
                true,
            )]);
            Response::json_v(
                200,
                &json::o(vec![(
                    "data",
                    json::o(vec![
                        ("models", models),
                        ("default", json::s("gpt-4o-realtime")),
                    ]),
                )]),
            )
        }
        "voice.session" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let action = body
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            match action.as_str() {
                "offer" => voice_offer(state, req, &body),
                "answer" => voice_answer(state, req, &body),
                "poll" => voice_poll(&body),
                "close" => voice_close(state, req, &body),
                "" => crate::middleware::schema_error::invalid_request(
                    "action is required",
                    Some("action"),
                ),
                other => crate::middleware::schema_error::invalid_request(
                    &format!("unknown action: {other}"),
                    Some("action"),
                ),
            }
        }
        _ => Response::empty(404),
    }
}

/// `{"action":"offer","sid":...,"sdp":...}` (optional `model`) -> stores the
/// offer, state becomes `waiting`.
fn voice_offer(state: &Arc<AppState>, req: &Request, body: &J) -> Response {
    let sid = body
        .get("sid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let sdp = body.get("sdp").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if sid.is_empty() {
        return crate::middleware::schema_error::invalid_request("sid is required", Some("sid"));
    }
    if sdp.is_empty() {
        return crate::middleware::schema_error::invalid_request("sdp is required", Some("sdp"));
    }
    let model = body
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let now = json::now_ms();
    let mut map = sessions().lock().unwrap();
    prune_expired(&mut map, now);
    if let Some(existing) = map.get(&sid) {
        let state_err = match existing.state {
            VoiceState::Closed => format!("voice session {} is closed", sid),
            _ => format!("an offer is already stored for voice session {}", sid),
        };
        return session_state_error(&state_err);
    }
    let session = VoiceSession {
        sid: sid.clone(),
        model,
        state: VoiceState::Waiting,
        offer: Some(sdp),
        answer: None,
        created: now,
        expires: now + SESSION_TTL_MS,
    };
    let doc = session_public(&session);
    map.insert(sid.clone(), session);
    drop(map);
    publish_session(state, req, &doc);
    data_response(doc)
}

/// `{"action":"answer","sid":...,"sdp":...}` -> attaches the answer to a
/// pending offer, state becomes `answered`.
fn voice_answer(state: &Arc<AppState>, req: &Request, body: &J) -> Response {
    let sid = body
        .get("sid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let sdp = body.get("sdp").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if sid.is_empty() {
        return crate::middleware::schema_error::invalid_request("sid is required", Some("sid"));
    }
    if sdp.is_empty() {
        return crate::middleware::schema_error::invalid_request("sdp is required", Some("sdp"));
    }
    let now = json::now_ms();
    let mut map = sessions().lock().unwrap();
    prune_expired(&mut map, now);
    let Some(session) = map.get_mut(&sid) else {
        return session_not_found(&sid);
    };
    match transition(session.state, "answer") {
        Ok(next) => {
            session.state = next;
            session.answer = Some(sdp);
        }
        Err(message) => return session_state_error(&message),
    }
    let doc = session_public(session);
    drop(map);
    publish_session(state, req, &doc);
    data_response(doc)
}

/// `{"action":"poll","sid":...}` -> the state machine read:
/// waiting / answered / closed (with the stored SDP envelopes).
fn voice_poll(body: &J) -> Response {
    let sid = body
        .get("sid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if sid.is_empty() {
        return crate::middleware::schema_error::invalid_request("sid is required", Some("sid"));
    }
    let now = json::now_ms();
    let mut map = sessions().lock().unwrap();
    prune_expired(&mut map, now);
    match map.get(&sid) {
        Some(session) => data_response(session_public(session)),
        None => session_not_found(&sid),
    }
}

/// `{"action":"close","sid":...}` -> closes the exchange (the record is
/// kept so late pollers see `closed` until the TTL sweeps it).
fn voice_close(state: &Arc<AppState>, req: &Request, body: &J) -> Response {
    let sid = body
        .get("sid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if sid.is_empty() {
        return crate::middleware::schema_error::invalid_request("sid is required", Some("sid"));
    }
    let now = json::now_ms();
    let mut map = sessions().lock().unwrap();
    prune_expired(&mut map, now);
    let Some(session) = map.get_mut(&sid) else {
        return session_not_found(&sid);
    };
    match transition(session.state, "close") {
        Ok(next) => session.state = next,
        Err(message) => return session_state_error(&message),
    }
    let doc = session_public(session);
    drop(map);
    publish_session(state, req, &doc);
    data_response(doc)
}

/// Lazy TTL sweep: expired records disappear on the next read of any kind
/// (no background job; unknown and expired are the same 404 to callers).
fn prune_expired(map: &mut HashMap<String, VoiceSession>, now: f64) {
    map.retain(|_, s| s.state == VoiceState::Closed || now <= s.expires);
}

fn voice_model(id: &str, name: &str, engine: &str, provider: &str, default: bool) -> J {
    json::o(vec![
        ("model", json::s(id)),
        ("name", json::s(name)),
        ("engine", json::s(engine)),
        ("provider", json::s(provider)),
        (
            "transports",
            json::a(vec![json::s("webrtc"), json::s("websocket")]),
        ),
        ("available", json::b(false)),
        ("default", json::b(default)),
    ])
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_state_machine_transitions() {
        // waiting -> answered -> closed is the happy path
        assert_eq!(transition(VoiceState::Waiting, "answer"), Ok(VoiceState::Answered));
        assert_eq!(transition(VoiceState::Answered, "close"), Ok(VoiceState::Closed));
        // waiting -> closed works too (the offerer can give up)
        assert_eq!(transition(VoiceState::Waiting, "close"), Ok(VoiceState::Closed));
        // a second offer is a protocol violation
        assert!(transition(VoiceState::Waiting, "offer").is_err());
        // a second answer is a protocol violation
        assert!(transition(VoiceState::Answered, "answer").is_err());
        // closed is terminal for everything
        assert!(transition(VoiceState::Closed, "answer").is_err());
        assert!(transition(VoiceState::Closed, "offer").is_err());
        assert!(transition(VoiceState::Closed, "close").is_err());
        // poll never mutates
        assert_eq!(transition(VoiceState::Waiting, "poll"), Ok(VoiceState::Waiting));
    }

    #[test]
    fn voice_sdp_envelopes_carry_through_the_record() {
        let now = json::now_ms();
        let session = VoiceSession {
            sid: "vs_test".to_string(),
            model: "gpt-4o-realtime".to_string(),
            state: VoiceState::Answered,
            offer: Some("v=0\r\no=- 1 2 IN IP4 127.0.0.1".to_string()),
            answer: Some("v=0\r\no=- 9 9 IN IP4 127.0.0.1".to_string()),
            created: now,
            expires: now + SESSION_TTL_MS,
        };
        let doc = session_public(&session);
        assert_eq!(doc.get("state").and_then(|v| v.as_str()), Some("answered"));
        assert_eq!(
            doc.get("offer").and_then(|v| v.as_str()),
            Some("v=0\r\no=- 1 2 IN IP4 127.0.0.1")
        );
        assert!(doc.get("answer").and_then(|v| v.as_str()).is_some());
        // ttl fields ride along so pollers can decide when to re-poll
        assert_eq!(doc.get("ttlMs").and_then(|v| v.as_f64()), Some(SESSION_TTL_MS));
    }

    #[test]
    fn voice_expired_sessions_are_pruned_lazily() {
        let mut map = HashMap::new();
        map.insert(
            "old".to_string(),
            VoiceSession {
                sid: "old".to_string(),
                model: String::new(),
                state: VoiceState::Waiting,
                offer: Some("v=0".to_string()),
                answer: None,
                created: 0.0,
                expires: 1.0,
            },
        );
        map.insert(
            "fresh".to_string(),
            VoiceSession {
                sid: "fresh".to_string(),
                model: String::new(),
                state: VoiceState::Waiting,
                offer: Some("v=0".to_string()),
                answer: None,
                created: 2.0,
                expires: 2.0 + SESSION_TTL_MS,
            },
        );
        prune_expired(&mut map, 2.0 + 1.0);
        assert!(!map.contains_key("old"), "expired record survived a read");
        assert!(map.contains_key("fresh"));
        // closed records are kept for late pollers until their own expiry
        map.insert(
            "closed".to_string(),
            VoiceSession {
                sid: "closed".to_string(),
                model: String::new(),
                state: VoiceState::Closed,
                offer: None,
                answer: None,
                created: 0.0,
                expires: 0.0,
            },
        );
        prune_expired(&mut map, 999.0);
        assert!(map.contains_key("closed"));
    }
}
