//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/drawing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { BorderChars, type BorderCharacters } from "@romatui/core"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum DiagramLineCornerStyle {
    Square,
    Rounded,
}
impl DiagramLineCornerStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagramLineCornerStyle::Square => "square",
            DiagramLineCornerStyle::Rounded => "rounded",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum DiagramLineStyle {
    Single,
    Heavy,
    Dashed,
}
impl DiagramLineStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagramLineStyle::Single => "single",
            DiagramLineStyle::Heavy => "heavy",
            DiagramLineStyle::Dashed => "dashed",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum DiagramArrowHeadStyle {
    Filled,
    Line,
}
impl DiagramArrowHeadStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagramArrowHeadStyle::Filled => "filled",
            DiagramArrowHeadStyle::Line => "line",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramDiamondCharacters {
    pub topLeft: String,
    pub topRight: String,
    pub upperLeft: String,
    pub upperLeftJoin: String,
    pub upperRightJoin: String,
    pub upperRight: String,
    pub vertical: String,
    pub lowerLeft: String,
    pub lowerLeftJoin: String,
    pub lowerRightJoin: String,
    pub lowerRight: String,
    pub bottomLeft: String,
    pub bottomRight: String,
    pub horizontal: String,
}
pub const DIAGRAM_ARROW_HEADS_SOURCE: &str = r#"new Set(["▶", "◀", "▼", "▲", "→", "←", "↓", "↑"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DIAGRAM_DIAMOND_CHARSItem {
    pub topLeft: String,
    pub topRight: String,
    pub upperLeft: String,
    pub upperLeftJoin: String,
    pub upperRightJoin: String,
    pub upperRight: String,
    pub vertical: String,
    pub lowerLeft: String,
    pub lowerLeftJoin: String,
    pub lowerRightJoin: String,
    pub lowerRight: String,
    pub bottomLeft: String,
    pub bottomRight: String,
    pub horizontal: String,
}

pub fn DIAGRAM_DIAMOND_CHARS() -> Vec<DIAGRAM_DIAMOND_CHARSItem> {
    vec![
        DIAGRAM_DIAMOND_CHARSItem { topLeft: "╭", topRight: "╮", upperLeft: "╭", upperLeftJoin: "╯", upperRightJoin: "╰", upperRight: "╮", vertical: "│", lowerLeft: "╰", lowerLeftJoin: "╮", lowerRightJoin: "╭", lowerRight: "╯", bottomLeft: "╰", bottomRight: "╯", horizontal: "─" },
    ]
}
// Original TypeScript signature (returns DiagramDiamondCharacters).
pub fn diagramDiamondCharactersFromBorder(_chars: BorderCharacters) {
    // return {
    //     topLeft: chars.topLeft,
    //     topRight: chars.topRight,
    //     upperLeft: chars.topLeft,
    //     upperLeftJoin: chars.bottomRight,
    //     upperRightJoin: chars.bottomLeft,
    //     upperRight: chars.topRight,
    //     vertical: chars.vertical,
    //     lowerLeft: chars.bottomLeft,
    //     lowerLeftJoin: chars.topRight,
    //     lowerRightJoin: chars.topLeft,
    //     lowerRight: chars.bottomRight,
    //     bottomLeft: chars.bottomLeft,
    //     bottomRight: chars.bottomRight,
    //     horizontal: chars.horizontal,
    //   }
}
// Original TypeScript signature (returns string).
pub fn diagramLineGlyph(_directions: String /* ReadonlySet<DiagramDirection> */, _cornerStyle: String /* DiagramLineCornerStyle = "square" */, _lineStyle: String /* DiagramLineStyle = "single" */) {
    // const up = directions.has("up")
    //   const down = directions.has("down")
    //   const left = directions.has("left")
    //   const right = directions.has("right")
    //   if (lineStyle === "heavy") {
    //     const chars = BorderChars.heavy
    //     if (up && down && left && right) return chars.cross
    //     if (up && down && right) return chars.leftT
    //     if (up && down && left) return chars.rightT
    //     if (left && right && down) return chars.topT
    //     if (left && right && up) return chars.bottomT
    //     if (up && right) return chars.bottomLeft
    //     if (up && left) return chars.bottomRight
    //     if (down && right) return chars.topLeft
    //     if (down && left) return chars.topRight
    //     if (up || down) return chars.vertical
    //     return chars.horizontal
    //   }
    //   if (up && down && left && right) return "┼"
    //   if (up && down && right) return "├"
    //   if (up && down && left) return "┤"
    //   if (left && right && down) return "┬"
    //   if (left && right && up) return "┴"
    //   if (up && right) return cornerStyle === "rounded" ? "╰" : "└"
    //   if (up && left) return cornerStyle === "rounded" ? "╯" : "┘"
    //   if (down && right) return cornerStyle === "rounded" ? "╭" : "┌"
    //   if (down && left) return cornerStyle === "rounded" ? "╮" : "┐"
    //   if (up || down) return "│"
    //   return "─"
}
// Original TypeScript signature (returns string | undefined).
pub fn mergeDiagramLineGlyph(_existing: String, _incoming: String, _cornerStyle: String /* DiagramLineCornerStyle = "square" */) {
    // const existingDirections = lineDirections(existing)
    //   const incomingDirections = lineDirections(incoming)
    //   if (!existingDirections || !incomingDirections) return undefined
    //
    //   return diagramLineGlyph(
    //     new Set([...existingDirections, ...incomingDirections]),
    //     cornerStyle,
    //     isHeavyLineGlyph(existing) && isHeavyLineGlyph(incoming) ? "heavy" : "single",
    //   )
}
// Original TypeScript signature (returns string).
pub fn diagramArrowHead(_direction: DiagramDirection, _style: String /* DiagramArrowHeadStyle = "filled" */) {
    // if (style === "line") {
    //     if (direction === "right") return "→"
    //     if (direction === "left") return "←"
    //     if (direction === "up") return "↑"
    //     return "↓"
    //   }
    //
    //   if (direction === "right") return "▶"
    //   if (direction === "left") return "◀"
    //   if (direction === "up") return "▲"
    //   return "▼"
}
// Original TypeScript signature (returns string).
pub fn diagramArrowHeadBetween(_from: DiagramPoint, _to: DiagramPoint, _style: String /* DiagramArrowHeadStyle = "filled" */) {
    // const direction = directionBetween(from, to)
    //   return direction ? diagramArrowHead(direction, style) : diagramArrowHead("right", style)
}
pub fn drawDiagramFrame(_bounds: DiagramBounds, _chars: BorderCharacters, _setCell: String /* (x: number, y: number, char: string) => void */) {
    // setCell(bounds.left, bounds.top, chars.topLeft)
    //   setCell(bounds.left + bounds.width - 1, bounds.top, chars.topRight)
    //   setCell(bounds.left, bounds.top + bounds.height - 1, chars.bottomLeft)
    //   setCell(bounds.left + bounds.width - 1, bounds.top + bounds.height - 1, chars.bottomRight)
    //   for (let x = bounds.left + 1; x < bounds.left + bounds.width - 1; x++) {
    //     setCell(x, bounds.top, chars.horizontal)
    //     setCell(x, bounds.top + bounds.height - 1, chars.horizontal)
    //   }
    //   for (let y = bounds.top + 1; y < bounds.top + bounds.height - 1; y++) {
    //     setCell(bounds.left, y, chars.vertical)
    //     setCell(bounds.left + bounds.width - 1, y, chars.vertical)
    //   }
}
pub fn fillDiagramFrameInterior(_bounds: DiagramBounds, _setCell: String /* (x: number, y: number) => void */) {
    // for (let y = bounds.top + 1; y < bounds.top + bounds.height - 1; y++) {
    //     for (let x = bounds.left + 1; x < bounds.left + bounds.width - 1; x++) setCell(x, y)
    //   }
}
pub fn drawDiagramDiamond(_bounds: DiagramBounds, _setCell: String /* (x: number, y: number, char: string) => void */, _chars: String /* DiagramDiamondCharacters = DIAGRAM_DIAMOND_CHARS */) {
    // const left = bounds.left
    //   const right = bounds.left + bounds.width - 1
    //   const top = bounds.top
    //   const bottom = bounds.top + bounds.height - 1
    //   const capInset = Math.min(2, Math.max(1, Math.floor((bounds.width - 1) / 2)))
    //   const capLeft = left + capInset
    //   const capRight = right - capInset
    //
    //   setCell(capLeft, top, chars.topLeft)
    //   for (let x = capLeft + 1; x < capRight; x++) setCell(x, top, chars.horizontal)
    //   setCell(capRight, top, chars.topRight)
    //
    //   setCell(left, top + 1, chars.upperLeft)
    //   for (let x = left + 1; x < capLeft; x++) setCell(x, top + 1, chars.horizontal)
    //   setCell(capLeft, top + 1, chars.upperLeftJoin)
    //   setCell(capRight, top + 1, chars.upperRightJoin)
    //   for (let x = capRight + 1; x < right; x++) setCell(x, top + 1, chars.horizontal)
    //   setCell(right, top + 1, chars.upperRight)
    //
    //   for (let y = top + 2; y < bottom - 1; y++) {
    //     setCell(left, y, chars.vertical)
    //     setCell(right, y, chars.vertical)
    //   }
    //
    //   setCell(left, bottom - 1, chars.lowerLeft)
    //   for (let x = left + 1; x < capLeft; x++) setCell(x, bottom - 1, chars.horizontal)
    //   setCell(capLeft, bottom - 1, chars.lowerLeftJoin)
    //   setCell(capRight, bottom - 1, chars.lowerRightJoin)
    //   for (let x = capRight + 1; x < right; x++) setCell(x, bottom - 1, chars.horizontal)
    //   setCell(right, bottom - 1, chars.lowerRight)
    //
    //   setCell(capLeft, bottom, chars.bottomLeft)
    //   for (let x = capLeft + 1; x < capRight; x++) setCell(x, bottom, chars.horizontal)
    //   setCell(capRight, bottom, chars.bottomRight)
}
pub fn drawOrthogonalPath(_points: Vec<String /* readonly DiagramPoint */>, _setCell: String /* (x: number, y: number, char: string) => void */, _options: String /* { cornerStyle?: DiagramLineCornerStyle; lineStyle?: DiagramLineStyle } = {} */) {
    // for (let index = 1; index < points.length; index++) {
    //     const from = points[index - 1]!
    //     const to = points[index]!
    //     const direction = directionBetween(from, to)
    //     if (!direction) continue
    //     const glyph = segmentGlyph(direction, options.lineStyle)
    //     let step = index === 1 ? 0 : 1
    //     walkOrthogonalSegment(from, to, index === 1, (point) => {
    //       if (options.lineStyle !== "dashed" || step % 2 === 0) setCell(point.x, point.y, glyph)
    //       step += 1
    //     })
    //   }
    //
    //   for (let index = 1; index < points.length - 1; index++) {
    //     const previous = points[index - 1]!
    //     const current = points[index]!
    //     const next = points[index + 1]!
    //     const fromDirection = directionBetween(current, previous)
    //     const toDirection = directionBetween(current, next)
    //     const directions = new Set<DiagramDirection>()
    //     if (fromDirection) directions.add(fromDirection)
    //     if (toDirection) directions.add(toDirection)
    //     setCell(
    //       current.x,
    //       current.y,
    //       diagramLineGlyph(directions, options.cornerStyle, options.lineStyle === "heavy" ? "heavy" : "single"),
    //     )
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const HEAVY_LINE_GLYPHS = new Set(Object.values(BorderChars.heavy))



function lineDirections(char: string): readonly DiagramDirection[] | undefined {
  switch (char) {
    case "─":
      return ["left", "right"]
    case "│":
      return ["up", "down"]
    case "━":
      return ["left", "right"]
    case "┃":
      return ["up", "down"]
    case "┌":
    case "╭":
    case "┏":
      return ["right", "down"]
    case "┐":
    case "╮":
    case "┓":
      return ["left", "down"]
    case "└":
    case "╰":
    case "┗":
      return ["up", "right"]
    case "┘":
    case "╯":
    case "┛":
      return ["up", "left"]
    case "├":
    case "┣":
      return ["up", "down", "right"]
    case "┤":
    case "┫":
      return ["up", "down", "left"]
    case "┬":
    case "┳":
      return ["left", "right", "down"]
    case "┴":
    case "┻":
      return ["left", "right", "up"]
    case "┼":
    case "╋":
      return ["up", "down", "left", "right"]
    default:
      return undefined
  }
}



function isHeavyLineGlyph(char: string): boolean {
  return HEAVY_LINE_GLYPHS.has(char)
}

function segmentGlyph(direction: DiagramDirection, lineStyle: DiagramLineStyle | undefined): string {
  const directions = new Set<DiagramDirection>(
    direction === "left" || direction === "right" ? ["left", "right"] : ["up", "down"],
  )
  return diagramLineGlyph(directions, "square", lineStyle === "heavy" ? "heavy" : "single")
}"#;
