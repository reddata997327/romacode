//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/legal/architect.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { modules } from "~/lib/font-content"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const module: i64 = 4;
pub const square: f64 = 0.425;
pub const rule_SOURCE: &str = r#"square / 2"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const formRow: f64 = 6.35;
pub const wholePixels_SOURCE: &str = r#"(value: number) => (Math.round((value * 96) / 25.4) * 25.4) / 96"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageItem {
    pub width: String,
    pub height: String,
}

pub fn page() -> Vec<PageItem> {
    vec![
        PageItem { width: 210, height: 297 },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SheetItem {
    pub a4: String,
    pub letter: String,
}

pub fn sheet() -> Vec<SheetItem> {
    vec![
        SheetItem { a4: 210.2, letter: 215.9 },
    ]
}
pub type Box = String /* { x: number */; // original: type Box = { x: number
pub type ArchitectLayout = String /* {
  version: 1
  cover: {
    /** The square-grid field, with an optional solid pattern ("o"/"c" from the font, a corner) or band. 
    field: Box & { pattern: "none" | "o" | "c" | "corner" */; // original: type ArchitectLayout = {
  version: 1
  cover: {
    /** The square-grid field, with an optional solid pattern ("o"/"c" from the font, a corner) or band. 
    field: Box & { pattern: "none" | "o" | "c" | "corner"
pub const coverConcepts: Vec<&str> = vec!["c1", "c2", "c3", "c4", "c5"];
pub const interiorConcepts: Vec<&str> = vec!["plain", "i1", "i2", "i3", "i4"];
pub type CoverConcept = String /* (typeof coverConcepts)[number] */; // original: type CoverConcept = (typeof coverConcepts)[number]
pub type InteriorConcept = String /* (typeof interiorConcepts)[number] */; // original: type InteriorConcept = (typeof interiorConcepts)[number]
pub const coverNames_SOURCE: &str = r#"{
  c1: "Full-bleed field",
  c2: "Field with a clean margin",
  c3: "Field stops above the title",
  c4: "Field with the font's “o” in solid squares",
  c5: "Field with a darker axis",
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InteriorNamesItem {
    pub plain: String,
    pub i1: String,
    pub i2: String,
    pub i3: String,
    pub i4: String,
}

pub fn interiorNames() -> Vec<InteriorNamesItem> {
    vec![
        InteriorNamesItem { plain: "No grid", i1: "Strip down the left edge", i2: "Strip in the meta column", i3: "Header band", i4: "Corner registration marks" },
    ]
}
// Original TypeScript signature (returns ArchitectLayout).
pub fn architectLayout(_coverConcept: CoverConcept, _interiorConcept: InteriorConcept) {
    // return structuredClone({ version: 1, cover: covers[coverConcept], interior: interiors[interiorConcept], text: {} })
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DefaultTextItem {
    pub kicker: String,
    pub project: String,
    pub number: String,
    pub name: String,
    pub date: String,
    pub versionLabel: String,
    pub sections: String,
    pub projectValue: String,
    pub headerLeft: String,
}

pub fn defaultText() -> Vec<DefaultTextItem> {
    vec![
        DefaultTextItem { kicker: "Romacode legal", project: "Project", number: "Number", name: "Name", date: "Date", versionLabel: "Version", sections: "Sections", projectValue: "Romacode", headerLeft: "romacode" },
    ]
}
pub type TextKey = String /* keyof typeof defaultText */; // original: type TextKey = keyof typeof defaultText
pub const label_SOURCE: &str = r#"(layout: ArchitectLayout, key: TextKey) => layout.text[key] ?? defaultText[key]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layoutKey: &str = "romacode-legal-architect-layout-v1";
// Original TypeScript signature (returns ArchitectLayout | undefined).
pub fn savedLayout() {
    // try {
    //     const value = JSON.parse(localStorage.getItem(layoutKey) ?? "null")
    //     return value?.version === 1 && value.cover && value.interior ? value : undefined
    //   } catch {
    //     return undefined
    //   }
}
pub const snap_SOURCE: &str = r#"(value: number) => Math.round(value / module) * module"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn fieldSvg(_field: String /* ArchitectLayout["cover"]["field"] */, _cutouts: Vec<Box>) {
    // // Centred in the field: as many squares as fit across, with the leftover split evenly so the outer
    //   // squares sit the same distance from both sides
}
pub fn gridSource(_width: f64, _height: f64, _area: String /* { x: number; y: number; w: number; h: number } */) {
    // const rects: string[] = []
    //   for (let y = area.y + module / 2; y + square / 2 <= area.y + area.h; y += module)
    //     for (let x = area.x + module / 2; x + square / 2 <= area.x + area.w; x += module)
    //       rects.push(
    //         `<rect x="${(x - square / 2).toFixed(3)}" y="${(y - square / 2).toFixed(3)}" width="${square}" height="${square}" fill="#626262"/>`,
    //       )
    //   return svgSource(width, height, rects.join(""))
}
pub fn architectCoverCss(_layout: ArchitectLayout) {
    // const c = layout.cover
    //   const parts = (["logo", "title", "form", "field"] as const).map((name) => {
    //     const item = c[name]
    //     const bottom = item.y + item.h / 2 > page.height / 2
    //     // The form block's and the title's edges land on whole CSS pixels (the cover's height is whole
    //     // pixels too), so their text baselines are painted where the layout puts them.
    //     const snap = name === "form" || name === "title" ? wholePixels : (value: number) => value
    //     const y = bottom
    //       ? `top: auto; bottom: ${mm(snap(page.height - item.y - item.h))};`
    //       : `top: ${mm(snap(item.y))}; bottom: auto;`
    //     const left = mm(item.x)
    //     // The logo is one image from the sheet's corner (logoImage), the same one the interior pages print.
    //     if (name === "logo")
    //       return `[data-architect-cover] [data-architect-part="logo"] { left: 0; top: 0; bottom: auto; width: ${mm(logoImage(item).width)}; height: ${mm(logoImage(item).height)}; ${item.visible ? "" : "display: none !important;"} }`
    //     return `[data-architect-cover] [data-architect-part="${name}"] { left: ${left}; width: ${mm(item.w)}; height: ${mm(snap(item.h))}; ${y} ${item.visible ? "" : "display: none !important;"} }`
    //   })
    //   return [
    //     // Every rule on the cover has the one rule weight.
    //     `[data-architect-cover] { --title-size: ${c.title.size}pt; --form-size: ${c.form.size}pt; --row: ${formRow}mm; --rule: ${rule}mm; }`,
    //     ...parts,
    //     // The field is drawn for the A4 sheet; on US Letter (a shorter page) it moves to stay centred.
    //     // US Letter is 17.5mm shorter and the title moves up with the bottom edge, so the field is cut
    //     // (the SVG slices from the top) to whole rows that end nearest 17.5mm higher: 16mm keeps one
    //     // more row of the 4mm grid than 17.5mm would, and lands closer.
    //     `@media print and (max-height: 285mm) { [data-architect-cover] [data-architect-part="field"] { left: ${mm(c.field.x + (sheet.letter - sheet.a4) / 2)}; height: ${mm(c.field.y + c.field.h > page.height / 2 ? c.field.h - 16 : c.field.h)}; overflow: hidden; } }`,
    //   ].join("\n")
}
pub type RunningFooter = String /* { title: string */; // original: type RunningFooter = { title: string
pub type RowMetrics = String /* { baseline: number */; // original: type RowMetrics = { baseline: number
pub const running_SOURCE: &str = r#"{ gap: 6, space: 3, row: (19 * 25.4) / 96, valueSize: 7 }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn ruleTop(_index: f64, _row: f64, _metrics: RowMetrics) {
    // return index * row + metrics.baseline + (row - metrics.cap - rule) / 2
}
pub fn logoImage(_logo: Box) {
    // const whole = (value: number) => (Math.ceil((value * 96) / 25.4) * 25.4) / 96
    //   const width = whole(logo.x + logo.w)
    //   const height = whole(logo.y + logo.h)
    //   return {
    //     width,
    //     height,
    //     source: svgSource(
    //       width,
    //       height,
    //       `<g transform="translate(${logo.x} ${logo.y}) scale(${logo.w / 240})">${logoMark}</g>`,
    //     ),
    //   }
}
pub fn footerTextTop(_metrics: RowMetrics) {
    // const baseline = running.gap + rule + running.space + metrics.cap
    //   return wholePixels(baseline - wholePixels(metrics.baseline))
}
pub fn rulesSvg(_count: f64, _row: f64, _width: f64, _metrics: RowMetrics) {
    // return Array.from(
    //     { length: count },
    //     (_, index) =>
    //       `<rect x="0" y="${ruleTop(index, row, metrics).toFixed(3)}" width="${width}" height="${rule}" fill="#000"/>`,
    //   ).join("")
}
// Original TypeScript signature (returns RowMetrics).
pub fn defaultMetrics(_size: f64, _row: f64) {
    // const em = (size * 25.4) / 72
    //   return { baseline: (row - 1.211 * em) / 2 + 0.969 * em, cap: 0.727 * em, shift: 0 }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Divider {
    Solid,
    Squares,
    Dashes,
    Double,
    Labelled,
    Dots,
}
impl Divider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Divider::Solid => "solid",
            Divider::Squares => "squares",
            Divider::Dashes => "dashes",
            Divider::Double => "double",
            Divider::Labelled => "labelled",
            Divider::Dots => "dots",
        }
    }
}
pub fn architectCss(_layout: ArchitectLayout, _footerRow: RunningFooter, _divider: String /* Divider = "solid" */) {
    // const c = layout.cover
    //   const i = layout.interior
    //   // The text area's edges are the page margins
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/*
 * The "architect" print style's layout: where every element of the cover and of the interior pages
 * sits, in millimetres on an A4 sheet (210 × 297). The cover concepts (c1–c5), the interior
 * concepts (i1–i4) and the layout editor (/dev/print-editor) all produce one of these, and the
 * print CSS is generated from it, so a layout saved in the editor is what the legal pages print.
 * Elements in the lower half of the cover are anchored to the bottom edge, so US Letter (18mm
 * shorter) keeps them in place.
 */

/**
 * The square grid's module (pitch) and square size, in mm: 0.425mm squares (about 1.2pt, well above
 * the ~0.1mm a printer can hold) every 4mm, so a row or column holds 25% more of them than at 5mm.
 */
/** The one weight of every rule (form blocks, tables, summary, colophon): half a grid square, about 0.6pt. */
/**
 * The cover form block's row pitch, in mm: 24 CSS pixels. Chromium paints text baselines on whole
 * CSS pixels, so a whole-pixel pitch (from a whole-pixel top) puts every row the same distance from
 * its rules.
 */
/** A length in mm, rounded to whole CSS pixels (96 per inch). */
/**
 * The real sheet widths in Chromium's print, in mm: its A4 is 595.92pt wide, and US Letter 612pt.
 * A full-width square grid spans the A4 sheet, so its outer squares sit the same distance from both
 * edges; on Letter it moves right by half the difference.
 */
 y: number; w: number; h: number; visible: boolean }

 band: "none" | "row" | "column"; bandAt: number }
    logo: Box
    title: Box & { size: number }
    form: Box & { size: number }
  }
  interior: {
    /** The text area: its edges are the @page margins. */
    body: Box
    /**
     * The meta column for section numbers, inside the text area. With `inMargin` the left margin is
     * the meta column: it holds the grid, and the numbers run in before the headings.
     */
    meta: { w: number; inMargin: boolean }
    /** The square grid on interior pages: a strip in the left margin, a band in the top margin, or corner marks. */
    grid: Box & { kind: "strip" | "band" | "marks" }
    /** The running footer: the document's values and the page number under a rule. */
    footer: { visible: boolean }
    /** Extra space above the text on the first interior page, in mm. */
    opening: number
    /** Body text size, in pt. */
    size: number
  }
  /** Edited labels and static text, by key; missing keys use the defaults. */
  text: Record<string, string>
}

const box = (x: number, y: number, w: number, h: number, visible = true): Box => ({ x, y, w, h, visible })

/**
 * The cover blocks every concept shares: one logo top left, the title and the form bottom left. The
 * form holds the reference, date and version, so nothing repeats them at the top.
 */
function cover(field: ArchitectLayout["cover"]["field"]): ArchitectLayout["cover"] {
  return {
    field,
    logo: box(15, 15, 10, 12.5),
    // The label and title, one group, halfway between the grid's last row (c3) and the form block's
    // top (the rule line one row above its first rule): about 16mm from the grid's last row to the
    // label's cap top, and from the title's baseline to the form. The box starts below the grid's
    // cutout margin, so the grid keeps its last row.
    title: { ...box(15, 197, 150, 28), size: 34 },
    // The form's rules end at the sheet's horizontal centre (x 105mm on A4).
    form: { ...box(15, 240, page.width / 2 - 15, 42), size: 8 },
  }
}

const covers: Record<CoverConcept, ArchitectLayout["cover"]> = {
  c1: cover({ ...box(0, 0, sheet.a4, 297), pattern: "none", band: "none", bandAt: 0 }),
  c2: cover({ ...box(15, 35, 180, 245), pattern: "none", band: "none", bandAt: 0 }),
  c3: cover({ ...box(0, 0, sheet.a4, 190), pattern: "none", band: "none", bandAt: 0 }),
  c4: cover({ ...box(15, 35, 180, 245), pattern: "o", band: "none", bandAt: 0 }),
  c5: cover({ ...box(15, 35, 180, 245), pattern: "none", band: "column", bandAt: 22 }),
}

const interiors: Record<InteriorConcept, ArchitectLayout["interior"]> = {
  // The default: the architect page system (meta column, numbered sections, running footer) and no grid.
  plain: {
    // 15mm margins left and right, as on the cover: the meta column starts on the logo's left edge,
    // the text column at 54mm, and the footer's centre is the sheet's centre.
    body: box(15, 32, 180, 244),
    meta: { w: 39, inMargin: false },
    grid: { ...box(0, 0, 0, 0, false), kind: "strip" },
    footer: { visible: true },
    opening: 0,
    size: 9,
  },
  i1: {
    body: box(36, 24, 154, 249),
    meta: { w: 26, inMargin: false },
    grid: { ...box(8, 24, 10, 249), kind: "strip" },
    footer: { visible: true },
    opening: 0,
    size: 9,
  },
  i2: {
    body: box(48, 24, 142, 249),
    meta: { w: 0, inMargin: true },
    grid: { ...box(18, 24, 22, 249), kind: "strip" },
    footer: { visible: true },
    opening: 0,
    size: 9,
  },
  i3: {
    body: box(22, 34, 168, 239),
    meta: { w: 34, inMargin: false },
    grid: { ...box(22, 15, 168, 5), kind: "band" },
    footer: { visible: true },
    opening: 0,
    size: 9,
  },
  i4: {
    body: box(24, 26, 166, 245),
    meta: { w: 34, inMargin: false },
    grid: { ...box(24, 26, 166, 245), kind: "marks" },
    footer: { visible: true },
    opening: 0,
    size: 9,
  },
}



/** The default labels and static text the editor can change. */
/** Where the editor keeps a custom layout; the print style uses it when present. */


/** Snaps a value in mm to the square grid. */
/** The squares of a field, as SVG markup in mm, centred in the field box. Solid squares form the pattern or band. */
 rows start that same distance below the top.
  const across = Math.floor((field.w - square) / module) + 1
  const inset = (field.w - ((across - 1) * module + square)) / 2
  const down = Math.floor((field.h - inset - square) / module) + 1
  const columns = Array.from({ length: Math.max(0, across) }, (_, i) => i)
  const rows = Array.from({ length: Math.max(0"#;
