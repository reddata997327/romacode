//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/tone.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./tone.css"
//   import { siteSettings } from "../settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const toneInputs_SOURCE: &str = r#"(saturation: number, balance: number) => ({
  "--tone-sat-pct": `${saturation}%`,
  "--tone-warm": `${Math.max(0, balance)}%`,
  "--tone-cool": `${Math.max(0, -balance)}%`,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const arcadeTone_SOURCE: &str = r#"() => toneInputs(siteSettings.arcadeSaturation, siteSettings.arcadeWhiteBalance)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const backdropColor_SOURCE: &str = r#"(saturation: number) =>
  `rgb(${[29, 29, 29].map((grey, index) => Math.round(grey + ([22, 30, 33][index] - grey) * (saturation / 100))).join(" ")})`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toneScript_SOURCE: &str = r#"`(()=>{let s=35,b=0"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The grade's inputs for tone.css, from Settings › 404 arcade › Saturation (0–100, percent of the
 * paintings' colour) and White balance (−100 cool to 100 warm).
 */
/** The page colour for the browser chrome: tone.css's --tone-backdrop (grey #1d1d1d, colour #161e21). */
/**
 * Runs inline before the scene is parsed, so the saved grade applies from the first paint: the same
 * inputs and browser chrome colour as above, from the saved settings (on the development server;
 * production, which has no Settings, keeps the defaults).
 */
${import.meta.env.DEV ? `try{const v=JSON.parse(localStorage.getItem("romacode-site-settings-v3")||"null");if(typeof v?.arcadeSaturation==="number")s=Math.min(100,Math.max(0,v.arcadeSaturation));if(typeof v?.arcadeWhiteBalance==="number")b=Math.min(100,Math.max(-100,v.arcadeWhiteBalance))}catch{}` : ""}const r=document.documentElement.style;r.setProperty("--tone-sat-pct",s+"%");r.setProperty("--tone-warm",Math.max(0,b)+"%");r.setProperty("--tone-cool",Math.max(0,-b)+"%");const c="rgb("+[29,29,29].map((g,i)=>Math.round(g+([22,30,33][i]-g)*(s/100))).join(" ")+")";document.querySelectorAll('meta[name="theme-color"]').forEach((m)=>{m.content=c})})()`"#;
