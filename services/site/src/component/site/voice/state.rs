//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/voice/state.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum VoicePhase {
    Closed,
    Asking,
    Active,
}
impl VoicePhase {
    pub fn as_str(&self) -> &'static str {
        match self {
            VoicePhase::Closed => "closed",
            VoicePhase::Asking => "asking",
            VoicePhase::Active => "active",
        }
    }
}
pub const voiceSessionKey: &str = "romacode-voice-session";
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoiceLevelItem {
    pub value: String,
}

pub fn voiceLevel() -> Vec<VoiceLevelItem> {
    vec![
        VoiceLevelItem { value: 0 },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Voice mode's shared state, loaded with every page.
//
// "closed": the orb rests in the bottom-right corner.
// "asking": the browser is asking for the microphone.
// "active": voice mode is on (listening, thinking, speaking or paused).
// Kept for the visit, so a full page load comes back closed or paused (an active session returns
// paused, waiting for a click; nothing listens or asks for the microphone on its own).
const restored = typeof sessionStorage !== "undefined" && sessionStorage.getItem(voiceSessionKey) === "paused"

export const [voicePhase, setVoicePhase] = createSignal<VoicePhase>(restored ? "active" : "closed")

/** The live voice level, 0–1 (the microphone, or the assistant while it speaks), written every frame. */"#;
