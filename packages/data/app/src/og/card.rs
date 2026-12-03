//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/og/card.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { formatTokens } from "../lib/format"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const width: i64 = 1200;
pub const height: i64 = 630;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OgFontFamiliesItem {
    pub latin: String,
    pub rest: String,
}

pub fn ogFontFamilies() -> Vec<OgFontFamiliesItem> {
    vec![
        OgFontFamiliesItem { latin: "OpenMono", rest: "OpenMono Rest" },
    ]
}
pub type OgCard = String /* | {
      kind: "model"
      path: string
      name: string
      // null for models without a known lab, such as stealth models.
      lab: { name: string */; // original: type OgCard = | {
      kind: "model"
      path: string
      name: string
      // null for models without a known lab, such as stealth models.
      lab: { name: string
pub type OgDay = String /* { date: string */; // original: type OgDay = { date: string
pub type SatoriElement = String /* { type: string */; // original: type SatoriElement = { type: string
pub fn ogCardElement(_card: OgCard, _sprite: String) {
    // return card.kind === "model" ? modelCard(card, sprite) : labCard(card, sprite)
}
pub fn iconSvg(_sprite: String, _id: String, _color: String) {
    // const match = sprite.match(new RegExp(`<symbol([^>]*)id="${id}"([^>]*)>([\\s\\S]*?)</symbol>`))
    //   if (!match) return ""
    //   const attrs = `${match[1]} ${match[2]}`
    //   const viewBox = attrs.match(/viewBox="([^"]+)"/)?.[1] ?? "0 0 24 24"
    //   const fill = attrs.match(/fill="([^"]+)"/)?.[1]
    //   return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}"${fill ? ` fill="${fill}"` : ""}>${match[3].replaceAll("currentColor", color)}</svg>`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The Open Graph card for model and lab pages, as a Satori element tree. Satori takes React-shaped elements; el()
// builds them as plain objects so Solid's JSX transform never sees them.
//
// The design is option A ("Headline"): the lab, the name set large, and one or two numbers on the banner's dot
// grid. Swapping the design means replacing modelCard() and labCard(); OgCard already carries the daily token series
// a chart design needs.


// Satori keeps one face per family name and weight, so each of the font's two files has a family name of its own
// and the card names both: the Latin file first, the rest for the characters it lacks.
 icon: string | null } | null
      // Last week's rank; null when the model wasn't ranked.
      rank: number | null
      // The page's two-month total; 0 before the model has any usage.
      tokens: number
      days: OgDay[]
      updatedAt: string | null
    }
  | {
      kind: "lab"
      path: string
      name: string
      icon: string | null
      tokens: number
      models: number
      days: OgDay[]
      updatedAt: string | null
    }

 tokens: number }

 props: Record<string, unknown> }



function modelCard(card: Extract<OgCard, { kind: "model" }>, sprite: string) {
  const lab = card.lab
  return frame(
    row(
      lab
        ? el(
            "div",
            { display: "flex", alignItems: "center", gap: 20, minWidth: 0, marginRight: 48 },
            ...(lab.icon ? [labAvatar(sprite, lab.icon)] : []),
            el(
              "div",
              { fontSize: 32, color: colors.faint, overflow: "hidden", whiteSpace: "nowrap", textOverflow: "ellipsis" },
              lab.name,
            ),
          )
        : el("div", {}),
      brand(),
    ),
    title(card.name),
    stats([
      ...(card.tokens > 0 && card.rank ? [stat(`#${card.rank}`, "Rank, last week")] : []),
      ...(card.tokens > 0 ? [stat(formatTokens(card.tokens), "Tokens, last 2 months")] : []),
    ]),
  )
}

function labCard(card: Extract<OgCard, { kind: "lab" }>, sprite: string) {
  return frame(
    row(card.icon ? labAvatar(sprite, card.icon) : el("div", {}), brand()),
    title(card.name),
    stats([
      ...(card.tokens > 0 ? [stat(formatTokens(card.tokens), "Tokens, last 2 months")] : []),
      stat(String(card.models), card.models === 1 ? "Model" : "Models"),
    ]),
  )
}

// The Data site's dark palette (src/routes/index.css, [data-stats-theme="dark"]).
const colors = {
  background: "#161616",
  text: "#ffffff",
  faint: "#a3a3a3",
  accent: "#8190ff",
  dot: "#292929",
}
const pad = 80

function frame(...children: SatoriElement[]) {
  return el(
    "div",
    {
      display: "flex",
      position: "relative",
      width,
      height,
      backgroundColor: colors.background,
      fontFamily: Object.values(ogFontFamilies).join(", "),
      color: colors.text,
    },
    dots(),
    el(
      "div",
      // The bottom inset clears the title X overlays on the card's bottom-left corner.
      { display: "flex", flexDirection: "column", position: "absolute", left: pad, top: 72, right: pad, bottom: 146 },
      ...children,
    ),
  )
}

// As tall as the lab avatar, so the header sits the same with or without one.
function row(...children: SatoriElement[]) {
  return el("div", { display: "flex", alignItems: "center", justifyContent: "space-between", height: 48 }, ...children)
}

function title(text: string) {
  // One line up to 104px; a name that would set smaller than 76px takes two lines at up to 72px, which leaves room
  // above and below it.
  const one = fitSize(text, width - pad * 2, 104, 1, 0)
  const size = one >= 76 ? one : fitSize(text, width - pad * 2, 72, 2, 40)
  return el(
    "div",
    { display: "flex", flexGrow: 1, alignItems: "center" },
    el("div", { fontSize: size, lineHeight: 1.08, letterSpacing: -size * 0.02, maxWidth: width - pad * 2 }, text),
  )
}

function stats(items: SatoriElement[]) {
  return el("div", { display: "flex", gap: 120 }, ...items)
}

function stat(value: string, label: string) {
  return el(
    "div",
    { display: "flex", flexDirection: "column", gap: 8, flexShrink: 0, whiteSpace: "nowrap" },
    el("div", { fontSize: 76, lineHeight: 1, letterSpacing: -2 }, value),
    el("div", { fontSize: 32, lineHeight: 1, color: colors.faint }, label),
  )
}

// The Romacode mark and DATA, the Data site's header lockup, its mark as tall as the lab avatar.
function brand() {
  const size = 40
  return el(
    "div",
    { display: "flex", alignItems: "center", gap: size * 0.62 },
    img(
      size * 1.2 * 0.8,
      size * 1.2,
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 300"><path d="M180 240H60V120H180V240Z" fill="#4b4b4b"/><path fill-rule="evenodd" d="M180 60H60V240H180V60ZM240 300H0V0H240V300Z" fill="#ffffff"/></svg>`,
    ),
    el("div", { fontSize: size, fontWeight: 700, letterSpacing: size * 0.08, lineHeight: 1 }, "DATA"),
  )
}

// The lab avatar from the lab and model page heroes: the lab's icon in white on the accent square.
function labAvatar(sprite: string, icon: string) {
  const size = 48
  const inner = size * (42 / 64)
  return el(
    "div",
    {
      display: "flex",
      alignItems: "center",
      justifyContent: "center",
      width: size,
      height: size,
      backgroundColor: colors.accent,
      flexShrink: 0,
    },
    img(inner, inner, iconSvg(sprite, icon, colors.text)),
  )
}

// The banner's dot grid: 8px squares on a 24px pitch, fading out down the card.
function dots() {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><defs><pattern id="p" x="-4" y="1" width="24" height="24" patternUnits="userSpaceOnUse"><rect width="8" height="8" fill="${colors.dot}"/></pattern><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="1"/><stop offset="0.6" stop-color="#fff" stop-opacity="0"/></linearGradient><mask id="m"><rect width="${width}" height="${height}" fill=""#;
