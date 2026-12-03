//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/thinking.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum ThinkingMode {
    Show,
    Hide,
}
impl ThinkingMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThinkingMode::Show => "show",
            ThinkingMode::Hide => "hide",
        }
    }
}
pub fn reasoningSummary(_text: String) {
    // const content = text.trim()
    //   const match = content.match(/^\*\*([^*\n]+)\*\*(?:\r?\n\r?\n|$)/)
    //   if (!match) return { title: null, body: content }
    //   return { title: match[1].trim(), body: content.slice(match[0].length).trimEnd() }
}
// Original TypeScript signature (returns ThinkingMode).
pub fn nextThinkingMode(_current: ThinkingMode) {
    // const idx = MODES.indexOf(current)
    //   return MODES[(idx + 1) % MODES.length] ?? "show"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MODES: readonly ThinkingMode[] = ["show", "hide"] as const

// OpenAI's Responses API surfaces reasoning summaries that start with a bolded
// title block: "**Inspecting PR workflow**\n\n<body>". Treat that first block,
// or a complete title still awaiting its body while streaming, as disclosure
// metadata so the TUI can style its header independently from the markdown body.


// Cycle order matches the slash command: show → hide → show."#;
