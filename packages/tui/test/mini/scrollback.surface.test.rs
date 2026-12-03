//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/scrollback.surface.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterEach, expect, test } from "bun:test"
//   import type { SessionMessageAssistantTool } from "@romacode/client/promise"
//   import { Writable } from "node:stream"
//   import {
//   import { ManualClock, MockTreeSitterClient, createTestRenderer, type TestRenderer } from "@opentui/core/testing"
//   import { monoSnapshot } from "../../src/mini/mono"
//   import { RunScrollbackStream } from "../../src/mini/scrollback.surface"
//   import { entryLook } from "../../src/mini/scrollback.shared"
//   import { entryGroupKey, entryWriter } from "../../src/mini/scrollback.writer"
//   import { RUN_THEME_FALLBACK, RUN_THEME_MONO, type RunTheme } from "../../src/mini/theme"
//   import type { StreamCommit } from "../../src/mini/types"
//   import { canonicalToolPart } from "./fixture/tool-part"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ClaimedCommit = {
  snapshot: {
    height: number
    getRealCharBytes(addLineBreaks?: boolean): Uint8Array
    destroy(): void
  }
  trailingNewline: boolean
}

const decoder = new TextDecoder()
const active: TestRenderer[] = []

afterEach(async () => {
  for (const renderer of active.splice(0)) {
    renderer.destroy()
    await renderer.closed
  }
})

function claim(renderer: TestRenderer): ClaimedCommit[] {
  // oxlint-disable-next-line no-restricted-globals -- OpenTUI does not expose its external-output queue publicly.
  const queue = Reflect.get(renderer, "externalOutputQueue")
  if (!queue || typeof queue !== "object" || !("claim" in queue) || typeof queue.claim !== "function") {
    throw new Error("renderer missing external output queue")
  }

  const commits = queue.claim()
  if (!Array.isArray(commits)) {
    throw new Error("renderer external output queue returned invalid commits")
  }

  return commits as ClaimedCommit[]
}

function renderCommit(commit: ClaimedCommit) {
  return decoder.decode(commit.snapshot.getRealCharBytes(true)).replace(/ +\n/g, "\n")
}

function render(commits: ClaimedCommit[]) {
  return commits.map(renderCommit).join("")
}

function renderRows(commit: ClaimedCommit, width = 80) {
  const raw = decoder.decode(commit.snapshot.getRealCharBytes(true))
  return Array.from({ length: commit.snapshot.height }, (_, index) =>
    raw.slice(index * width, (index + 1) * width).trimEnd(),
  )
}

function destroy(commits: ClaimedCommit[]) {
  for (const commit of commits) {
    commit.snapshot.destroy()
  }
}

async function setup(
  input: {
    width?: number
    wrote?: boolean
    theme?: RunTheme
    onThemeRelease?: (theme: RunTheme) => void
    mono?: boolean
    failHighlight?: boolean
    markdown?: "source" | "rendered"
  } = {},
) {
  const out = await createTestRenderer({
    width: input.width ?? 80,
    screenMode: "split-footer",
    footerHeight: 6,
    externalOutputMode: "capture-stdout",
    consoleMode: "disabled",
  })
  active.push(out.renderer)
  if (input.mono) out.renderer.on(CliRenderEvents.EXTERNAL_OUTPUT, monoSnapshot)

  const treeSitterClient = new MockTreeSitterClient({ autoResolveTimeout: 0 })
  treeSitterClient.setMockResult({ highlights: [] })
  if (input.failHighlight) {
    treeSitterClient.highlightOnce = async () => {
      throw new Error("highlight failed")
    }
  }

  return {
    renderer: out.renderer,
    renderOnce: out.renderOnce,
    externalOutput: out.externalOutput,
    scrollback: new RunScrollbackStream(out.renderer, input.theme ?? RUN_THEME_FALLBACK, {
      treeSitterClient,
      wrote: input.wrote ?? false,
      onThemeRelease: input.onThemeRelease,
      mono: input.mono,
      markdown: input.markdown,
    }),
  }
}

function assistant(text: string, phase: StreamCommit["phase"] = "progress"): StreamCommit {
  return {
    kind: "assistant",
    text,
    phase,
    source: "assistant",
    messageID: "msg-1",
    partID: "part-1",
  }
}

function reasoning(text: string, phase: StreamCommit["phase"] = "progress"): StreamCommit {
  return {
    kind: "reasoning",
    text,
    phase,
    source: "reasoning",
    messageID: "msg-r-1",
    partID: "part-r-1",
  }
}

test("turn summary starts at the left edge", async () => {
  const out = await setup()

  try {
    await out.scrollback.writeTurnSummary({ agent: "Build", model: "Little Frank", duration: "2.2s" })

    const commits = claim(out.renderer)
    try {
      expect(renderRows(commits.at(-1)!)[0]).toBe("Build · Little Frank · 2.2s")
    } finally {
      destroy(commits)
    }
  } finally {
    out.scrollback.destroy()
  }
})

test("theme swaps restyle active reasoning without resetting the stream", async () => {
  const owner = new ResourceContext({ objectCapacity: 8, renderCellsMax: 1 })
  const previousSyntax = SyntaxStyle.fromStyles({ default: { fg: "#123456" } }, owner)
  const nextSyntax = SyntaxStyle.fromStyles({ default: { fg: "#abcdef" } }, owner)
  const released: RunTheme[] = []
  const previous = {
    ...RUN_THEME_FALLBACK,
    block: {
      ...RUN_THEME_FALLBACK.block,
      syntax: previousSyntax,
    },
  }
  const next = {
    ...RUN_THEME_FALLBACK,
    block: {
      ...RUN_THEME_FALLBACK.block,
      syntax: nextSyntax,
    },
  }
  const out = await setup({ theme: previous, onThemeRelease: (theme) => released.push(theme) })

  try {
    await out.scrollback.append(reasoning("before"))
    const previousBound = activeSyntax(out.scrollback)!
    expect(previousBound).not.toBe(previousSyntax)
    expect(previousBound.getAllStyles()).toEqual(previousSyntax.getAllStyles())

    out.scrollback.setTheme(next)
    const nextBound = activeSyntax(out.scrollback)!
    expect(nextBound).not.toBe(nextSyntax)
    expect(nextBound.getAllStyles()).toEqual(nextSyntax.getAllStyles())
    expect(previousBound.getAllStyles()).toEqual(previousSyntax.getAllStyles())
    expect(released).toEqual([])

    await out.scrollback.append(reasoning("after"))
    expect(activeSyntax(out.scrollback)).toBe(nextBound)
    expect(released).toEqual([previous])
    expect(() => previousBound.getAllStyles()).toThrow()
    await out.scrollback.complete()
    expect(() => nextBound.getAllStyles()).toThrow()
    expect(nextSyntax.getStyle("default")?.fg?.toInts()).toEqual(RGBA.fromHex("#abcdef").toInts())
  } finally {
    out.scrollback.destroy()
    destroy(claim(out.renderer))
    previousSyntax.destroy()
    nextSyntax.destroy()
    owner.destroy()
  }
})

function activeSyntax(scrollback: RunScrollbackStream) {
  // oxlint-disable-next-line no-restricted-globals -- RunScrollbackStream does not expose its active entry publicly.
  const entry = Reflect.get(scrollback, "active") as { renderable?: { syntaxStyle?: SyntaxStyle } } | undefined
  return entry?.renderable?.syntaxStyle
}

test("static scrollback owns its bound style without releasing the source theme", async () => {
  const out = await setup()
  const syntax = SyntaxStyle.fromStyles({ default: { fg: "#12"#;
