//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/proxy-machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub status: String /* "open" } | { readonly status: "closed" */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Event {
    pub type: String /* "close" */,
}
pub type ProxyEffect = String /* "shutdown" */; // original: type ProxyEffect = "shutdown"
pub type Transition = String /* { readonly state: State */; // original: type Transition = { readonly state: State
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InitialItem {
    pub status: String,
}

pub fn initial() -> Vec<InitialItem> {
    vec![
        InitialItem { status: "open" },
    ]
}
// Original TypeScript signature (returns Transition).
pub fn transition(_state: State, _event: Event) {
    // if (state.status === "closed") return { state, effects: [] }
    //
    //   switch (event.type) {
    //     case "close":
    //       return { state: CLOSED, effects: ["shutdown"] }
    //   }
}
pub fn admits(_state: State) {
    // return state.status === "open"
}
#[derive(Debug, Clone, PartialEq)]
pub enum ReadState {
    Idle,
    Reading,
    Ended,
    Destroyed,
}
impl ReadState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReadState::Idle => "idle",
            ReadState::Reading => "reading",
            ReadState::Ended => "ended",
            ReadState::Destroyed => "destroyed",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ReadEvent {
    Pull,
    Chunk,
    Eof,
    Destroyed,
}
impl ReadEvent {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReadEvent::Pull => "pull",
            ReadEvent::Chunk => "chunk",
            ReadEvent::Eof => "eof",
            ReadEvent::Destroyed => "destroyed",
        }
    }
}
// Original TypeScript signature (returns ReadState).
pub fn transitionRead(_state: ReadState, _event: ReadEvent) {
    // if (state === "destroyed") return state
    //
    //   if (event === "destroyed") return "destroyed"
    //
    //   if (event === "pull") return state === "idle" ? "reading" : state
    //
    //   if (state !== "reading") return state
    //
    //   return event === "eof" ? "ended" : "idle"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The desktop proxy's listener and the read side of each tunnel socket it hands to Chromium.

/** `shutdown` aborts pending connects and destroys every tunnel and client socket, once. */
 readonly effects: readonly ProxyEffect[] }

const CLOSED: State = { status: "closed" }



/**
 * Whether a client connection or a tunnel that just opened may join the proxy. One that arrives
 * after `close` is destroyed instead, since shutdown already ran.
 */


/**
 * One tunnel socket's read side: at most one transport read in flight, and no reads after EOF or
 * destruction.
 */
/** Chromium pulled, a transport read answered with data or EOF, or the socket was destroyed. */
/** Returns `state` itself when the event does not apply, so callers compare to see whether to act. */"#;
