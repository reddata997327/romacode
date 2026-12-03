//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/games.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ButtonAction = String /* { label: string */; // original: type ButtonAction = { label: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Game {
    pub id: String /* "blackout" | "getaway" | "carrier" */,
    pub name: String,
    pub genre: String,
    pub cover: String,
    pub buttons: Vec<String /* (ButtonAction | undefined) */>,
    pub hint: String,
    pub launch: String,
}
pub const games_SOURCE: &str = r#"[
  {
    id: "blackout",
    name: "Blackout",
    genre: "Stealth shooter",
    cover: "/arcade404/cover-blackout.webp",
    buttons: [
      { label: "Fire", mouse: true },
      key("Reload", "KeyR", "r"),
      key("Sprint", "ShiftLeft", "Shift"),
      key("Use", "KeyE", "e"),
      key("Equip", "KeyG", "g"),
      key("Melee", "KeyV", "v"),
    ],
    hint: "WASD move · mouse aim · click shoot",
    launch: "?practice",
  },
  {
    id: "getaway",
    name: "Getaway",
    genre: "Cops and robbers",
    cover: "/arcade404/cover-getaway.webp",
    buttons: [
      key("Drift", "Space", " "),
      key("Nitro", "ShiftLeft", "Shift"),
      key("Gadget", "KeyQ", "q"),
      key("Engine", "KeyH", "h"),
      undefined,
      undefined,
    ],
    hint: "WASD drive · Space drift · Shift nitro",
    launch: "?solo",
  },
  {
    id: "carrier",
    name: "Carrier",
    genre: "Naval combat",
    cover: "/arcade404/cover-carrier.webp",
    buttons: [
      key("Fire", "Space", " "),
      key("Boost", "ShiftLeft", "Shift"),
      key("Flares", "KeyF", "f"),
      key("Deploy", "KeyE", "e"),
      key("Camera", "KeyC", "c"),
      key("Map", "KeyG", "g"),
    ],
    hint: "WASD steer · mouse look · E deploy",
    // Carrier has no solo mode: its menu asks for a callsign and joins a live room.
    launch: "",
  },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const gameUrl_SOURCE: &str = r#"(game: Game) =>
  `${import.meta.env.DEV ? `/arcade-proxy/${game.id}/` : `https://anoma.ly/arcade/${game.id}/`}${game.launch}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const publicGameUrl_SOURCE: &str = r#"(id: Game["id"]) => `https://anoma.ly/arcade/${id}/`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn sendKey(_frame: HTMLIFrameElement, _type: String /* "keydown" | "keyup" */, _code: String, _value: String) {
    // const win = frameWindow(frame)
    //   if (!win) return false
    //   // From the focused element (or the body) it bubbles up to the window, where the games listen.
    //   const target = win.document.activeElement ?? win.document.body
    //   target.dispatchEvent(new win.KeyboardEvent(type, { code, key: value, bubbles: true, cancelable: true }))
    //   return true
}
pub fn sendMouse(_frame: HTMLIFrameElement, _type: String /* "mousedown" | "mouseup" */, _at: String /* { x: number; y: number } */) {
    // const win = frameWindow(frame)
    //   if (!win) return false
    //   const x = at?.x ?? win.innerWidth / 2
    //   const y = at?.y ?? win.innerHeight / 2
    //   const target = win.document.elementFromPoint(x, y) ?? win.document.body
    //   const init = {
    //     clientX: x,
    //     clientY: y,
    //     button: 0,
    //     buttons: type === "mousedown" ? 1 : 0,
    //     bubbles: true,
    //     cancelable: true,
    //   }
    //   target.dispatchEvent(
    //     new win.PointerEvent(type === "mousedown" ? "pointerdown" : "pointerup", {
    //       ...init,
    //       pointerId: 1,
    //       pointerType: "mouse",
    //       isPrimary: true,
    //     }),
    //   )
    //   target.dispatchEvent(new win.MouseEvent(type, init))
    //   return true
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The Anomaly Arcade games (anoma.ly/arcade) and their controls, from the arcade repo's docs/controls.md. */

 code: string; key: string } | { label: string; mouse: true }

const key = (label: string, code: string, value: string): ButtonAction => ({ label, code, key: value })

/**
 * Where the game loads. In development the Vite server proxies anoma.ly/arcade under our own
 * origin (/arcade-proxy, vite.config.ts), so the touch panel can dispatch synthetic input into
 * the same-origin frame.
 * TODO(arcade-input-bridge): production cannot reach into the cross-origin frame. It needs the
 * arcade's embed mode: an allowlisted `postMessage` bridge (`arcade-input` key and pointer
 * messages fed into each game's input) plus `frame-ancestors https://github.com/reddata997327/romacode`.
 */
/** Synthetic input for the dev proxy. Returns false when the frame is cross-origin. */


/** Synthetic mouse button on the game's canvas, at the frame's centre or a given point. */


type FrameWindow = Window & typeof globalThis

function frameWindow(frame: HTMLIFrameElement | undefined) {
  try {
    const win = frame?.contentWindow as FrameWindow | null | undefined
    // Reading the document throws on a cross-origin frame.
    return win && win.document ? win : undefined
  } catch {
    return undefined
  }
}"#;
