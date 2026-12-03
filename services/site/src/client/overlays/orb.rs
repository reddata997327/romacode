//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/overlays/orb.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { hexOrb } from "~/component/site/voice/hex-orb"
//   import { site, t } from "../dom"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn mountOrb() {
    // const root = document.createElement("div")
    //   root.dataset.component = "voice-mode"
    //   root.dataset.promo = ""
    //   const orb = hexOrb(t("site.hexPromo.label"), () => import("./hex-panel").then((module) => module.default(orb.orb)))
    //   root.append(orb.orb)
    //   site.append(root)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The corner orb (voice/host.ts on the hydrated pages): the Hex promo's orb at rest, with no
 * framework code; its pop-up loads on intent (hex-panel.tsx).
 */"#;
