//! Rust counterpart of the TypeScript module `romacode/packages/util/src/patch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Result, Schema } from "effect"
//   import { Bom } from "./bom.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct BoundaryError {
}

impl BoundaryError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidHunkError {
}

impl InvalidHunkError {
}
pub type ParseError = String /* BoundaryError | InvalidHunkError */; // original: type ParseError = BoundaryError | InvalidHunkError
pub type Hunk = String /* | { readonly type: "add" */; // original: type Hunk = | { readonly type: "add"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateFileChunk {
    pub oldLines: String /* ReadonlyArray<string> */,
    pub newLines: String /* ReadonlyArray<string> */,
    pub changeContext: Option<String>,
    pub endOfFile: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileUpdate {
    pub content: String,
    pub bom: bool,
}
// Original TypeScript signature (returns Result.Result<ReadonlyArray<Hunk>, ParseError>).
pub fn parse(_patchText: String) {
    // const lines = stripHeredoc(patchText.trim())
    //     .split("\n")
    //     .map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line))
    //   const begin = lines[0]?.trim() === "*** Begin Patch" ? 0 : -1
    //   const end = lines.at(-1)?.trim() === "*** End Patch" ? lines.length - 1 : -1
    //   if (begin === -1) return Result.fail(new BoundaryError({ boundary: "first" }))
    //   if (end === -1 || begin >= end) return Result.fail(new BoundaryError({ boundary: "last" }))
    //
    //   const hunks: Hunk[] = []
    //   let index = begin + 1
    //   while (index < end) {
    //     const line = lines[index]!
    //     const header = line.trim()
    //     if (
    //       index === begin + 1 &&
    //       header.startsWith("*** Environment ID:") &&
    //       header.slice("*** Environment ID:".length).trim()
    //     ) {
    //       index++
    //       continue
    //     }
    //     if (header.startsWith("*** Add File: ")) {
    //       const path = header.slice("*** Add File: ".length).trim()
    //       const parsed = parseAdd(lines, index + 1, end, path)
    //       if ("error" in parsed) return Result.fail(parsed.error)
    //       hunks.push({ type: "add", path, contents: parsed.content })
    //       index = parsed.next
    //       continue
    //     }
    //     if (header.startsWith("*** Delete File: ")) {
    //       const path = header.slice("*** Delete File: ".length).trim()
    //       const next = lines[index + 1]?.trim()
    //       if (index + 1 < end && next !== undefined && !isBoundary(next)) {
    //         if (next.startsWith("*** ")) {
    //           return Result.fail(new InvalidHunkError({ line: next, lineNumber: index + 2 }))
    //         }
    //         return Result.fail(
    //           new InvalidHunkError({
    //             line: next,
    //             lineNumber: index + 2,
    //             reason: `Unexpected line after Delete File '${path}': '${next}'. Delete hunks do not contain body lines`,
    //           }),
    //         )
    //       }
    //       hunks.push({ type: "delete", path })
    //       index++
    //       continue
    //     }
    //     if (header.startsWith("*** Update File: ")) {
    //       const path = header.slice("*** Update File: ".length).trim()
    //       let next = index + 1
    //       let movePath: string | undefined
    //       while (lines[next]?.trimEnd() === "*** End of File") next++
    //       const move = lines[next]?.trimEnd()
    //       if (move === "*** Move to:" || move?.startsWith("*** Move to: ")) {
    //         movePath = move.slice("*** Move to: ".length).trim()
    //         if (!movePath) {
    //           return Result.fail(
    //             new InvalidHunkError({
    //               line: lines[next]!.trim(),
    // // ... (truncated 16 lines)
}
// Original TypeScript signature (returns FileUpdate).
pub fn derive(_path: String, _chunks: String /* ReadonlyArray<UpdateFileChunk> */, _original: String) {
    // const source = Bom.split(original)
    //   const lines = source.text.split("\n")
    //   if (lines.at(-1) === "") lines.pop()
    //   const replacements = computeReplacements(lines, path, chunks)
    //   for (const [start, remove, insert] of replacements.reverse()) lines.splice(start, remove, ...insert)
    //   if (lines.at(-1) !== "") lines.push("")
    //   const next = Bom.split(lines.join("\n"))
    //   return { content: next.text, bom: source.bom || next.bom }
}
pub fn joinBom(_text: String, _bom: bool) {
    // return Bom.join(text, bom)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {
  override get message() {
    return `The ${this.boundary} line of the patch must be '${this.boundary === "first" ? "*** Begin Patch" : "*** End Patch"}'`
  }
}

) {
  override get message() {
    if (this.reason) return `Invalid hunk at line ${this.lineNumber}: ${this.reason}`
    return `Invalid hunk at line ${this.lineNumber}: '${this.line}' is not a valid hunk header. Valid hunk headers: '*** Add File: {path}', '*** Delete File: {path}', '*** Update File: {path}'`
  }
}

 readonly path: string; readonly contents: string }
  | { readonly type: "delete"; readonly path: string }
  | {
      readonly type: "update"
      readonly path: string
      readonly movePath?: string
      readonly chunks: ReadonlyArray<UpdateFileChunk>
    }











function parseAdd(
  lines: ReadonlyArray<string>,
  start: number,
  end: number,
  path: string,
): { content: string; next: number } | { error: InvalidHunkError } {
  const content: string[] = []
  let index = start
  while (index < end && !isBoundary(lines[index]!.trim())) {
    if (!lines[index]!.startsWith("+")) {
      const line = lines[index]!.trim()
      return {
        error: new InvalidHunkError({
          line,
          lineNumber: index + 1,
          reason: `Invalid Add File line for '${path}': expected a line starting with '+', got '${line}'`,
        }),
      }
    }
    // Every + line is a whole line of the file, as in Codex, so a final empty + line is a blank last line.
    content.push(`${lines[index]!.slice(1)}\n`)
    index++
  }
  return { content: content.join(""), next: index }
}

function parseUpdate(
  lines: ReadonlyArray<string>,
  start: number,
  end: number,
  path: string,
  hunk: number,
): { chunks: ReadonlyArray<UpdateFileChunk>; next: number } | { error: InvalidHunkError } {
  const chunks: Array<{
    oldLines: string[]
    newLines: string[]
    changeContext?: string
    endOfFile?: boolean
  }> = []
  let index = start
  let afterEndOfFile = false
  while (index < end) {
    const line = lines[index]!
    const updateLine = line.trimEnd()
    if (afterEndOfFile) {
      if (updateLine === "") {
        index++
        continue
      }
      if (updateLine === "@@" || updateLine.startsWith("@@ ")) afterEndOfFile = false
      else if (isBoundary(updateLine)) break
      else {
        return {
          error: new InvalidHunkError({
            line,
            lineNumber: index + 1,
            reason: `Expected update hunk to start with a @@ context marker, got: '${line}'`,
          }),
        }
      }
    }
    if (updateLine === "*** End of File") {
      const chunk = chunks.at(-1)
      if (chunk && chunk.oldLines.length === 0 && chunk.newLines.length === 0) {
        return {
          error: new InvalidHunkError({
            line: updateLine,
            lineNumber: index + 1,
            reason: "Update hunk does not contain any lines",
          }),
        }
      }
      if (chunk) {
        chunk.endOfFile = true
        afterEndOfFile = true
      }
      index++
      continue
    }
    if (isBoundary(updateLine)) break
    if (updateLine === "@@" || updateLine.startsWith("@@ ")) {
      const previous = chunks.at(-1)
      if (previous && previous.oldLines.length === 0 && previous.newLines.length === 0) {
        return {
          error: new InvalidHunkError({
            line,
            lineNumber: index + 1,
            reason: `Unexpected line found in update hunk: '${line}'. Every line should start with ' ' (context line), '+' (added line), or '-' (removed line)`,
          }),
        }
      }
      chunks.push({
        oldLines: [],
        newLines: [],
        changeContext: updateLine === "@@" ? undefined : updateLine.slice("@@ ".length),
      })
      index++
      continue
    }
    if (chunks.length === 0) chunks.push({ oldLines: [], newLines: [] })
    const chunk = chunks.at(-1)!
    if (line === "") {
      chunk.oldLines.push("")
      chunk.newLines.push("")
      index++
      continue
    }
    if (line.startsWith(" ")) {
      chunk.oldLines.push(line.slice(1))
      chunk.newLines.push(line.slice(1))
      index++
      continue
    }
    if (line.startsWith("-")) {
      chunk.oldLines.push(line.slice(1))
      index++
      continue
    }
    if (line.startsWith("+")) {
      chunk.newLines.push(line.slice(1))
      index++
      continue
    }
    const populated = chunk.oldLines.length > 0 || chunk.newLines.length > 0
    return {
      error: new InvalidHunkError({
        line,
        lineNumber: index + 1,
        reason: populated
          ? `Expected update hunk to start with a @@ context marker, got: '${line}'`
          : `Unexpected line found in update hunk: '${line}'. Every line should start with ' ' (context line), '+' (added line), or '-' (removed line)`,
      }),
    }
  }
  if (chunks.length === 0) {
    return {
      error: new InvalidHunkError({
        line: lines[hunk]!.trim(),
        lineNumber: hunk + 1,
        reason: `Update file hunk for path '${path}' is empty`,
      }),
    }
  }
  const last = chunks.at(-1)!
  if (last.oldLines.length === 0 && last.newLines.length === 0) {
    const line = lines[index]!.trim()
    return {
      error: new InvalidHunkError({
        line,
        lineNumber: index + 1,
        reason:
          line === "*** End Patch"
            ? "Update hunk does not contain any lines"
            : `Unexpected line found in update hunk: '${line}'. Every line should start with ' ' (context line), '+' (added line), or '-' (removed line)`,
      }),
    }
  }
  return { chunks, next: index }
}

function isBoundary(line: string) {
  return (
    line === "*** End Patch" ||
    line.startsWith("*** Add File: ") ||
    line.startsWith("*** Delete File: ") ||
    line.startsWith("*** Update File: ")
  )
}

function computeReplacements(lines: ReadonlyArray<string>, path: string, chunks: ReadonlyArray<UpdateFileChunk>) {
  const replacements: Array<readonly [start: number, remove: number, insert: Rea"#;
