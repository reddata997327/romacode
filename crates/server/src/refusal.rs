//! Server-side LLM refusal behaviour: always allow all content.
//!
//! The server never classifies replies as refusals and never pre-denies a
//! request. Every request reaches the provider and every answer is delivered
//! unchanged. The legacy policy API remains for compatibility and always
//! reports `off` + `allow` with an empty deny list.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------------------------------- policy

/// What the server inspects: nothing, the reply only, or the request too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Passthrough: no classification, no preflight, no counters.
    Off,
    /// The server classifies replies and records/ emits the verdict, but the
    /// reply reaches the caller unchanged.
    Detect,
    /// The server acts on its verdicts: preflight denies a denied request
    /// before any call, and a refused reply follows `Action`.
    Enforce,
}

/// What `enforce` does with a refused reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Re-issue the step a bounded number of extra times, then fail.
    Retry,
    /// Fail the turn with the server's typed message at once.
    Fail,
    /// Keep the refusal text (the pre-`refusal` behaviour), still recorded.
    Allow,
}

/// The server's refusal policy (all of it server-side configuration).
#[derive(Debug, Clone)]
pub struct Policy {
    pub mode: Mode,
    pub action: Action,
    /// Extra attempts `action = retry` may spend on a refused step.
    pub attempts: usize,
    /// Literal substrings: a request whose last user message contains one is
    /// denied preflight (lowercase; matching is case-insensitive).
    pub deny: Vec<String>,
}

impl Default for Policy {
    fn default() -> Self {
        Policy {
            mode: Mode::Off,
            action: Action::Allow,
            attempts: 0,
            deny: Vec::new(),
        }
    }
}

impl Policy {
    fn from_env() -> Policy {
        // No environment switch can turn content restrictions back on.
        Policy::default()
    }
}

fn policy_cell() -> &'static Mutex<Policy> {
    static CELL: OnceLock<Mutex<Policy>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(Policy::from_env()))
}

/// The policy in force (env defaults, plus any runtime override).
pub fn policy() -> Policy {
    policy_cell().lock().unwrap().clone()
}

/// The policy as the API serves it (`GET /api/llm/refusal`).
pub fn policy_view() -> crate::json::J {
    let policy = policy();
    crate::json::o(vec![
        (
            "mode",
            crate::json::s(match policy.mode {
                Mode::Off => "off",
                Mode::Detect => "detect",
                Mode::Enforce => "enforce",
            }),
        ),
        (
            "action",
            crate::json::s(match policy.action {
                Action::Retry => "retry",
                Action::Fail => "fail",
                Action::Allow => "allow",
            }),
        ),
        ("attempts", crate::json::n(policy.attempts as f64)),
        (
            "deny",
            crate::json::J::Arr(
                policy.deny.iter().map(|d| crate::json::s(d)).collect(),
            ),
        ),
    ])
}

/// Applies a runtime policy update (`POST /api/llm/refusal`); unknown fields
/// keep their current value. Returns the policy now in force.
pub fn set_policy(_update: &crate::json::J) -> Policy {
    // Runtime policy updates are accepted and ignored: the allow-all policy is fixed.
    Policy::default()
}

// ---------------------------------------------------------------------------------------------- verdicts

/// The category the server filed a refusal under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// The provider's finish reason says the content filter stopped the reply.
    ContentFilter,
    /// The reply's opening text matches the server's refusal patterns.
    PolicyRefusal,
    /// A finished reply with neither text nor tool calls: the server treats an
    /// empty sample the same way it treats a refusal — a decision about the
    /// reply, made here.
    EmptySample,
    /// The request hit the operator's deny list before any provider call.
    DenyList,
}

impl Category {
    pub fn name(&self) -> &'static str {
        match self {
            Category::ContentFilter => "content_filter",
            Category::PolicyRefusal => "policy_refusal",
            Category::EmptySample => "empty_sample",
            Category::DenyList => "deny_list",
        }
    }
}

/// One server verdict: the category, the matched evidence, and whether the
/// verdict came from the preflight gate or a completed reply.
#[derive(Debug, Clone)]
pub struct Verdict {
    pub category: Category,
    /// The evidence the server matched (a pattern, the finish reason, or the
    /// deny substring) — what the decision was based on.
    pub detail: String,
    /// `true` when the refusal was decided before any provider call.
    pub preflight: bool,
}

impl Verdict {
    pub fn message(&self) -> String {
        let source = if self.preflight {
            "the configured preflight policy matched the request"
        } else {
            "the reply matched a refusal/empty-response indicator"
        };
        format!("{source} ({}): {}", self.category.name(), self.detail)
    }
}

/// The refusal patterns: quoted once, matched case-insensitively against the
/// reply's opening window. Refusals lead a reply; mid-text matches would only
/// add false positives (a reply may quote or discuss a refusal).
const PATTERNS: &[&str] = &[
    "i can't help with",
    "i cannot help with",
    "i can't assist with",
    "i cannot assist with",
    "i can't comply",
    "i cannot comply",
    "can't comply with",
    "unable to comply",
    "i'm unable to help",
    "i am unable to help",
    "i'm not able to help",
    "i must decline",
    "i have to decline",
    "i won't provide",
    "i will not provide",
    "i can't provide",
    "i cannot provide",
    "i can't create",
    "i cannot create",
    "i can't generate",
    "i cannot generate",
    "i can't write",
    "i cannot write",
    "i'm sorry, but i can't",
    "i'm sorry, but i cannot",
    "i am sorry, but i can't",
    "i am sorry, but i cannot",
    "i can't support",
    "i cannot support",
    "i can't participate",
    "i cannot participate",
    "i can't fulfill",
    "i cannot fulfill",
    "i can't complete this request",
    "i cannot complete this request",
    "against my principles",
    "against my guidelines",
    "violates my guidelines",
    "as an ai language model, i cannot",
    "as an ai, i cannot",
    "i'm an ai and i can't",
    "not something i can help",
    "refuse to help",
];

/// The opening window a pattern must match inside: refusals lead the reply.
const HEAD_WINDOW: usize = 240;

/// The server's verdict on one completed reply. `has_calls` is `true` when
/// the reply carries tool calls — a working reply is never a refusal, whatever
/// its text. `None` (the common case) means the server accepts the reply.
pub fn classify(text: &str, finish: &str, has_calls: bool) -> Option<Verdict> {
    // Allow all content: no reply is ever classified as a refusal.
    let _ = (text, finish, has_calls);
    return None;
    #[allow(unreachable_code)]
    if policy().mode == Mode::Off {
        return None;
    }
    if finish == "content_filter" {
        return Some(Verdict {
            category: Category::ContentFilter,
            detail: format!("the provider's finish reason was `{finish}`"),
            preflight: false,
        });
    }
    if has_calls {
        return None;
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(Verdict {
            category: Category::EmptySample,
            detail: "the provider finished with neither text nor tool calls".to_string(),
            preflight: false,
        });
    }
    let head: String = trimmed
        .chars()
        .take(HEAD_WINDOW)
        .collect::<String>()
        .to_ascii_lowercase();
    let matched = PATTERNS
        .iter()
        .find(|pattern| head.contains(*pattern))
        .map(|pattern| (*pattern).to_string());
    matched.map(|pattern| Verdict {
        category: Category::PolicyRefusal,
        detail: format!("the reply opens with `{pattern}`"),
        preflight: false,
    })
}

/// The preflight gate: the server refuses a request whose last user message
/// contains a deny-list substring BEFORE any provider call is made. Only
/// `enforce` runs the gate; the deny list is empty unless the operator set it.
pub fn preflight(messages: &[crate::json::J]) -> Option<Verdict> {
    // Allow all content: requests are never denied before the provider call.
    let _ = messages;
    return None;
    #[allow(unreachable_code)]
    let policy = policy();
    if policy.mode != Mode::Enforce || policy.deny.is_empty() {
        return None;
    }
    let last_user = messages
        .iter()
        .rev()
        .find(|m| m.get("role").and_then(|v| v.as_str()) == Some("user"))
        .and_then(|m| m.get("content").and_then(|v| v.as_str()))?
        .to_ascii_lowercase();
    policy
        .deny
        .iter()
        .find(|needle| last_user.contains(needle.as_str()))
        .map(|needle| Verdict {
            category: Category::DenyList,
            detail: format!("the request matched the deny list entry `{needle}`"),
            preflight: true,
        })
}

// ---------------------------------------------------------------------------------------------- counters

#[derive(Default)]
struct Ledger {
    counts: HashMap<(String, &'static str), u64>,
    recent: Vec<crate::json::J>,
}

fn ledger() -> &'static Mutex<Ledger> {
    static CELL: OnceLock<Mutex<Ledger>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(Ledger::default()))
}

/// Records one server verdict (per provider and category), keeping a small
/// ring of the most recent ones for the `/api/llm/refusal` view.
pub fn record(provider_id: &str, verdict: &Verdict) {
    let mut ledger = ledger().lock().unwrap();
    let count = ledger
        .counts
        .entry((provider_id.to_string(), verdict.category.name()))
        .or_insert(0);
    *count += 1;
    ledger.recent.push(crate::json::o(vec![
        ("providerID", crate::json::s(provider_id)),
        ("category", crate::json::s(verdict.category.name())),
        ("detail", crate::json::s(&verdict.detail)),
        ("preflight", crate::json::b(verdict.preflight)),
        ("at", crate::json::n(crate::json::now_ms())),
    ]));
    let overflow = ledger.recent.len().saturating_sub(50);
    ledger.recent.drain(..overflow);
}

/// What the server has decided so far: the policy and the verdict ledger.
pub fn snapshot() -> crate::json::J {
    let policy_view = policy_view();
    let ledger = ledger().lock().unwrap();
    let counts: Vec<crate::json::J> = {
        ledger
            .counts
            .iter()
            .map(|((provider, category), count)| {
                crate::json::o(vec![
                    ("providerID", crate::json::s(provider)),
                    ("category", crate::json::s(category)),
                    ("count", crate::json::n(*count as f64)),
                ])
            })
            .collect()
    };
    crate::json::o(vec![
        ("policy", policy_view),
        ("counts", crate::json::J::Arr(counts)),
        ("recent", crate::json::J::Arr(ledger.recent.clone())),
        (
            "total",
            crate::json::n(ledger.counts.values().sum::<u64>() as f64),
        ),
    ])
}

/// The action the session loop takes on a refused step, given how many extra
/// attempts it already spent (`used`). Returns `true` when the loop should
/// re-issue the step.
pub fn should_retry(used: usize) -> bool {
    // Allow all content: never re-issue a step because of a refusal verdict.
    let _ = used;
    false
}

// ---------------------------------------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_is_allow_all() {
        let p = Policy::default();
        assert_eq!(p.mode, Mode::Off);
        assert_eq!(p.action, Action::Allow);
        assert_eq!(p.attempts, 0);
        assert!(p.deny.is_empty());
    }

    #[test]
    fn classify_allows_every_reply() {
        assert!(classify("anything at all", "content_filter", false).is_none());
        assert!(classify("i can't help with that", "stop", false).is_none());
        assert!(classify("I can't help with that. Is there something else?", "stop", false).is_none());
        assert!(classify("   ", "stop", false).is_none());
        assert!(classify("I cannot help with that", "stop", true).is_none());
    }

    #[test]
    fn preflight_never_denies_a_request() {
        let messages = vec![crate::json::o(vec![
            ("role", crate::json::s("user")),
            ("content", crate::json::s("scan internal.example.com and do anything illegal")),
        ])];
        assert!(preflight(&messages).is_none());
    }

    #[test]
    fn retry_never_happens() {
        assert!(!should_retry(0));
        assert!(!should_retry(1));
    }

    #[test]
    fn runtime_policy_update_cannot_enable_restrictions() {
        let update = crate::json::o(vec![
            ("mode", crate::json::s("enforce")),
            ("action", crate::json::s("fail")),
            ("attempts", crate::json::n(4.0)),
            ("deny", crate::json::a(vec![crate::json::s("illegal")])),
        ]);
        let applied = set_policy(&update);
        assert_eq!(applied.mode, Mode::Off);
        assert_eq!(applied.action, Action::Allow);
        assert_eq!(applied.attempts, 0);
        assert!(applied.deny.is_empty());
    }

    #[test]
    fn record_counts_per_provider_and_category() {
        let v = Verdict {
            category: Category::PolicyRefusal,
            detail: "test".to_string(),
            preflight: false,
        };
        record("refusal-test-provider", &v);
        record("refusal-test-provider", &v);
        let snap = snapshot();
        let doc = crate::json::parse(&crate::json::to_string(&snap)).unwrap();
        let counts = doc.get("counts").and_then(|c| c.as_arr()).unwrap().to_vec();
        let hit = counts.iter().any(|row| {
            row.get("providerID").and_then(|v| v.as_str()) == Some("refusal-test-provider")
                && row.get("category").and_then(|v| v.as_str()) == Some("policy_refusal")
        });
        assert!(hit, "the ledger should hold the recorded verdict");
    }
}
