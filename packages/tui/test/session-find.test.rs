//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/session-find.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { InputRenderable, RGBA, TextareaRenderable, type TextChunk } from "@opentui/core"
//   import type { SessionMessageInfo } from "@romacode/client"
//   import {
//   import type { SessionRow } from "../src/routes/session/rows"
//   import { createAppFixture } from "./fixture/app"
//   import { directory, json } from "./fixture/tui-client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const chunk = (text: string): TextChunk => ({ __isChunk: true, text })

describe("find", () => {
  test("matches plain text without case, ignoring surrounding whitespace", () => {
    expect(findPattern("   ")).toBeUndefined()
    expect(findRanges("Needle, needle, NEEDLE", findPattern(" needle "))).toEqual([
      { start: 0, end: 6 },
      { start: 8, end: 14 },
      { start: 16, end: 22 },
    ])
    // Regex syntax is literal, and occurrences do not overlap.
    expect(findRanges("a.b axb (x)", findPattern("a.b"))).toEqual([{ start: 0, end: 3 }])
    expect(findRanges("call (x) now", findPattern("(x)"))).toEqual([{ start: 5, end: 8 }])
    expect(findRanges("aaaa", findPattern("aa"))).toEqual([
      { start: 0, end: 2 },
      { start: 2, end: 4 },
    ])
    // Case changes keep the same pattern source, so the current match survives them.
    expect(findPattern("Needle")?.source).toBe(findPattern("needle")?.source)
  })

  test("matches a capital whose lowercase form is longer, like dotted capital I", () => {
    expect(findRanges("Tell me about İstanbul", findPattern("İstanbul"))).toEqual([{ start: 14, end: 22 }])
    expect(findRanges("Tell me about İstanbul", findPattern("İSTANBUL"))).toEqual([{ start: 14, end: 22 }])
    expect(findPattern("İStanbul")?.source).toBe(findPattern("İstanbul")?.source)
  })

  test("searches prompts, assistant text and compaction summaries in transcript order, not reasoning or tools", () => {
    const messages: Record<string, SessionMessageInfo> = {
      u1: { id: "u1", type: "user", text: "find the needle", time: { created: 1 } } as SessionMessageInfo,
      c1: {
        id: "c1",
        type: "compaction",
        status: "completed",
        reason: "manual",
        summary: " a needle summary ",
        time: { created: 2 },
      } as SessionMessageInfo,
      c2: {
        id: "c2",
        type: "compaction",
        status: "failed",
        reason: "manual",
        error: { type: "aborted", message: "needle cancelled" },
        time: { created: 3 },
      } as unknown as SessionMessageInfo,
      a1: {
        id: "a1",
        type: "assistant",
        content: [
          { type: "reasoning", text: "needle in my thoughts" },
          { type: "text", text: "  first needle  " },
          { type: "tool", id: "tool-1", name: "grep", state: { status: "completed", input: { pattern: "needle" } } },
          { type: "text", text: "second needle" },
        ],
      } as unknown as SessionMessageInfo,
    }
    const rows = [
      { type: "message", messageID: "u1" },
      { type: "message", messageID: "c1" },
      { type: "message", messageID: "c2" },
      { type: "part", ref: { messageID: "a1", partID: "reasoning:0" } },
      { type: "part", ref: { messageID: "a1", partID: "text:0" } },
      { type: "part", ref: { messageID: "a1", partID: "tool-1" } },
      { type: "part", ref: { messageID: "a1", partID: "text:1" } },
    ] satisfies SessionRow[]
    const parts = findParts(rows, (id) => messages[id])
    expect(parts).toEqual([
      { messageID: "u1", partID: "message", text: "find the needle" },
      { messageID: "c1", partID: "message", text: "a needle summary" },
      { messageID: "a1", partID: "text:0", text: "first needle" },
      { messageID: "a1", partID: "text:1", text: "second needle" },
    ])
    expect(findMatches(parts, findPattern("needle")).map((match) => match.partID)).toEqual([
      "message",
      "message",
      "text:0",
      "text:1",
    ])
  })

  test("counts what a rendered part shows over its source", () => {
    const parts = [
      { messageID: "a1", partID: "text:0", text: "```typescript\nconst x = 1\n```\n\nWe use typescript" },
      { messageID: "a1", partID: "text:1", text: "more typescript" },
    ]
    // The fence's info string is not shown, so the first part shows one match, not two.
    expect(findMatches(parts, findPattern("typescript"), (part) => (part.partID === "text:0" ? 1 : undefined))).toEqual(
      [
        { messageID: "a1", partID: "text:0", occurrence: 0 },
        { messageID: "a1", partID: "text:1", occurrence: 0 },
      ],
    )
    expect(findMatches(parts, undefined)).toEqual([])
  })

  test("maps source matches onto concealed markdown chunks", () => {
    // `**bold** text` renders as "bold text": the asterisks have no chunk.
    const chunks = [chunk("bold"), chunk(" text")]
    const sources = [
      { start: 2, end: 6 },
      { start: 8, end: 13 },
    ]
    expect(displayRanges(chunks, sources, [{ start: 9, end: 13 }])).toEqual([{ start: 5, end: 9 }])
    // A match over the markers covers only what is shown.
    expect(displayRanges(chunks, sources, [{ start: 0, end: 8 }])).toEqual([{ start: 0, end: 4 }])
    expect(displayRanges(chunks, sources, [{ start: 6, end: 8 }])).toEqual([])
    expect(displayRanges(chunks, sources.slice(1), [{ start: 0, end: 4 }])).toEqual([])
  })

  test("paints ranges across chunk boundaries", () => {
    const bg = RGBA.fromHex("#ff0000")
    const painted = paintChunks([chunk("Hello "), chunk("world")], [{ start: 4, end: 8 }], (piece) => ({
      ...piece,
      bg,
    }))
    expect(painted.map((piece) => [piece.text, piece.bg === bg])).toEqual([
      ["Hell", false],
      ["o ", true],
      ["wo", true],
      ["rld", false],
    ])
  })

  test("finds the wrapped row that shows an offset", () => {
    const text = "alpha beta gamma\nsecond"
    // Wrapped at 11 columns: "alpha beta " | "gamma" | "second".
    const info = {
      lineStartCols: [0, 11, 17],
      lineWidthCols: [11, 5, 6],
      lineWidthColsMax: 11,
      lineSources: [0, 0, 1],
      lineWraps: [0, 1, 0],
    }
    expect(offsetRow(info, text, text.indexOf("beta"))).toBe(0)
    expect(offsetRow(info, text, text.indexOf("gamma"))).toBe(1)
    expect(offsetRow(info, text, text.indexOf("second"))).toBe(2)
  })
})

test("Find highlights prompts and markdown, moves between matches, and clears on close", async () => {
  const sessionID = "ses_find"
  "#;
