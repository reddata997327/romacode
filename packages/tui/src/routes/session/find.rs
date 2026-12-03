//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/find.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageInfo } from "@romacode/client"
//   import type { LineInfo, TextChunk } from "@opentui/core"
//   import { stringWidth } from "../../util/string-width"
//   import { resolvePart, type SessionRow } from "./rows"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type FindPart = String /* { messageID: string */; // original: type FindPart = { messageID: string
pub type FindMatch = String /* { messageID: string */; // original: type FindMatch = { messageID: string
pub type FindRange = String /* { start: number */; // original: type FindRange = { start: number
pub fn findParts(_rows: Vec<String /* readonly SessionRow */>, _message: String /* (messageID: string) => SessionMessageInfo */) {
    // return rows.flatMap((row): FindPart[] => {
    //     if (row.type === "message") {
    //       const item = message(row.messageID)
    //       if (item?.type === "user") return item.text ? [{ messageID: item.id, partID: "message", text: item.text }] : []
    //       if (item?.type !== "compaction") return []
    //       // CompactionMessage renders the trimmed summary, or the error of a compaction that failed but was not cancelled.
    //       const text = (
    //         item.status !== "failed" ? item.summary : item.error.type === "aborted" ? "" : item.error.message
    //       ).trim()
    //       return text ? [{ messageID: item.id, partID: "message", text }] : []
    //     }
    //     if (row.type !== "part") return []
    //     const item = message(row.ref.messageID)
    //     if (item?.type !== "assistant") return []
    //     const part = resolvePart(item, row.ref.partID)
    //     // TextPart renders the trimmed text.
    //     return part?.type === "text" ? [{ messageID: item.id, partID: row.ref.partID, text: part.text.trim() }] : []
    //   })
}
pub fn findPattern(_query: String) {
    // // Lowercased so queries that differ only in case compare equal by source. A character whose lowercase form is
    //   // longer (İ becomes i + U+0307) stays as typed: the expansion would never match it, and the i flag folds case.
    //   const text = Array.from(query.trim(), (char) =>
    //     char.toLowerCase().length === char.length ? char.toLowerCase() : char,
    //   ).join("")
    //   if (!text) return
    //   return new RegExp(text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "giu")
}
// Original TypeScript signature (returns FindRange[]).
pub fn findRanges(_text: String, _pattern: RegExp) {
    // if (!pattern) return []
    //   return [...text.matchAll(pattern)].map((match) => ({ start: match.index, end: match.index + match[0].length }))
}
pub fn sameFindMatch(_a: FindMatch, _b: FindMatch) {
    // return !!a && !!b && a.messageID === b.messageID && a.partID === b.partID && a.occurrence === b.occurrence
}
pub fn findMatches(_parts: Vec<String /* readonly FindPart */>, _pattern: RegExp, _shown: String /* (part: FindPart) => number | undefined = () => undefined */) {
    // if (!pattern) return []
    //   return parts.flatMap((part) =>
    //     Array.from({ length: shown(part) ?? findRanges(part.text, pattern).length }, (_, occurrence) => ({
    //       messageID: part.messageID,
    //       partID: part.partID,
    //       occurrence,
    //     })),
    //   )
}
// Original TypeScript signature (returns Range[]).
pub fn displayRanges(_chunks: Vec<String /* readonly TextChunk */>, _sources: Vec<String /* readonly FindRange */>, _ranges: Vec<String /* readonly Range */>) {
    // if (sources.length !== chunks.length) return []
    //   let length = 0
    //   const starts = chunks.map((chunk) => {
    //     const start = length
    //     length += chunk.text.length
    //     return start
    //   })
    //   // A chunk whose text differs in length from its source replaced concealed markup; it maps as a whole.
    //   const verbatim = (index: number) => chunks[index]!.text.length === sources[index]!.end - sources[index]!.start
    //   const startOf = (offset: number) => {
    //     const index = sources.findIndex((source) => source.end > offset)
    //     if (index === -1) return length
    //     const source = sources[index]!
    //     return starts[index]! + (offset > source.start && verbatim(index) ? offset - source.start : 0)
    //   }
    //   const endOf = (offset: number) => {
    //     const index = sources.findLastIndex((source) => source.start < offset)
    //     if (index === -1) return 0
    //     const source = sources[index]!
    //     return (
    //       starts[index]! + (offset < source.end && verbatim(index) ? offset - source.start : chunks[index]!.text.length)
    //     )
    //   }
    //   return ranges.flatMap((range) => {
    //     const start = startOf(range.start)
    //     const end = endOf(range.end)
    //     return end > start ? [{ ...range, start, end }] : []
    //   })
}
pub fn paintChunks(_chunks: Vec<String /* readonly Chunk */>, _ranges: Vec<String /* readonly Range */>, _paint: String /* (chunk: Chunk, range: Range) => Chunk */) {
    // let offset = 0
    //   return chunks.flatMap((chunk) => {
    //     const start = offset
    //     offset += chunk.text.length
    //     const covering = ranges.filter((range) => range.start < offset && range.end > start)
    //     if (covering.length === 0) return [chunk]
    //     const cuts = [
    //       start,
    //       ...covering.flatMap((range) => [Math.max(range.start, start), Math.min(range.end, offset)]),
    //       offset,
    //     ]
    //     // Even pieces sit between ranges, odd pieces inside covering[(index - 1) / 2].
    //     return cuts.slice(1).flatMap((end, index) => {
    //       const text = chunk.text.slice(cuts[index]! - start, end - start)
    //       if (!text) return []
    //       return [index % 2 ? paint({ ...chunk, text }, covering[(index - 1) / 2]!) : { ...chunk, text }]
    //     })
    //   })
}
pub fn offsetRow(_info: LineInfo, _text: String, _offset: f64) {
    // const lines = text.slice(0, offset).split("\n")
    //   const line = lines.length - 1
    //   const column = stringWidth(lines[line]!)
    //   const first = info.lineSources.indexOf(line)
    //   if (first === -1) return 0
    //   const wraps = info.lineSources.slice(first).findIndex((source, index) => {
    //     if (index === 0) return false
    //     return source !== line || info.lineStartCols[first + index]! - info.lineStartCols[first]! > column
    //   })
    //   return wraps === -1 ? info.lineSources.length - 1 : first + wraps - 1
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A user prompt or assistant text part, keyed like its transcript anchor. */
 partID: string; text: string }
 partID: string; occurrence: number }
 end: number }

/**
 * Searchable text in transcript order: prompts, assistant text and compaction summaries, not reasoning or tool
 * output.
 */


/** Plain, case-insensitive text; surrounding whitespace in the query is ignored. */


/** Non-overlapping occurrences, in order. */




/**
 * Each part's matches, as many as `shown` says it displays: markdown hides fence info strings, markers and link
 * targets, and joins text the source splits. A part that has not rendered for the pattern counts its source.
 */


/**
 * Maps ranges in a highlighted block's source onto the text of its chunks, using the source range
 * OpenTUI reports for each chunk. Concealed markup has no chunk, so a range that only covers
 * concealed text is dropped.
 */


/** Splits chunks at the ranges, offsets into their joined text, and paints each covered piece. */


/** Visual row, from the renderable's top, that shows the text offset after wrapping. */"#;
