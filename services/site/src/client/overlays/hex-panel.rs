//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/overlays/hex-panel.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import HexPanel from "~/component/site/voice/hex-panel"
//   import { swap } from "../solid"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn hexPanel(_orb: HTMLButtonElement) {
    // let toggle = () => {}
    //   const spot = document.createElement("span")
    //   orb.before(spot)
    //   await swap(() => <HexPanel orb={orb} toggle={(run) => (toggle = run)} />, spot)
    //   return () => toggle()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The Hex promo's pop-up (hex-panel.tsx), rendered in front of the orb as hex-promo.tsx does, once
 * the orb is first hovered, focused or pressed (hex-orb.ts). Resolves with what a click on it does.
 */"#;
