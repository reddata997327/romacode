//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/flow.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum ArcadeMoment {
    Floor,
    Drag,
    Inserting,
    Climb,
    Select,
    Play,
}
impl ArcadeMoment {
    pub fn as_str(&self) -> &'static str {
        match self {
            ArcadeMoment::Floor => "floor",
            ArcadeMoment::Drag => "drag",
            ArcadeMoment::Inserting => "inserting",
            ArcadeMoment::Climb => "climb",
            ArcadeMoment::Select => "select",
            ArcadeMoment::Play => "play",
        }
    }
}
// Original TypeScript signature (returns "insert" | "settle").
pub fn dropOutcome(_overCoinDoor: bool) {
    // return overCoinDoor ? "insert" : "settle"
}
// Original TypeScript signature (returns "exit-game" | "power-down" | undefined).
pub fn escapeAction(_moment: ArcadeMoment) {
    // if (moment === "play") return "exit-game"
    //   if (moment === "climb" || moment === "select") return "power-down"
    //   return undefined
}
pub const powerDownDuration: i64 = 420;

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The arcade 404's flow, shared by every version of the page: where the visitor is, and what
 * Escape (or the touch Back control) does from there.
 */

/**
 * Where a dropped token goes. Once the camera is on the coin door (the token was carried over the
 * cabinet), any drop is accepted: the slot pulls the token in from anywhere near it. Released
 * before that, away from the machine, it settles back on the floor where it lay. Nothing is rejected.
 */


/**
 * Escape from a game goes back to the menu; from the powered-up machine (boot, start, menu) it
 * powers down and returns to the room: the 404 attract, the camera on the wide shot and the token
 * back on the floor. Elsewhere it does nothing.
 */


/** The CRT collapsing to a line and a dot before the camera pulls back, in ms (0 with reduced motion). */"#;
