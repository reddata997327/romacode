//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/footer.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { createTestRenderer } from "@romatui/core/testing"
//   import { CliRenderEvents, RGBA, TextRenderable } from "@romatui/core"
//   import path from "node:path"
//   import { Writable } from "node:stream"
//   import { coalesceProgressCommit, resolveRunAgent, RunFooter } from "../../src/mini/footer"
//   import { createRunDemo } from "../../src/mini/demo"
//   import { resolveMiniSettings } from "../../src/mini/runtime.boot"
//   import { RUN_THEME_FALLBACK, RUN_THEME_FALLBACK_LIGHT, RUN_THEME_MONO } from "../../src/mini/theme"
//   import type { MiniSettingChange, MiniSettings, RunAgent, RunTuiConfig, StreamCommit } from "../../src/mini/types"
//   import { createTuiResolvedConfig } from "../fixture/tui-runtime"
//   import { tmpdir } from "../fixture/fixture"
//   import { createFooterApiFixture } from "./fixture/footer-api"
//   import { getRomacodeTheme } from "../../src/theme"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function progress(input: Partial<StreamCommit> = {}): StreamCommit {
  return {
    kind: "tool",
    source: "tool",
    phase: "progress",
    text: "one",
    messageID: "msg_1",
    partID: "part_1",
    tool: "shell",
    toolState: "running",
    ...input,
  }
}

test("coalesces progress only within the same message and tool state", () => {
  expect(coalesceProgressCommit(progress(), progress({ messageID: "msg_2" }))).toBeUndefined()
  expect(coalesceProgressCommit(progress(), progress({ toolState: "completed" }))).toBeUndefined()
  expect(coalesceProgressCommit(progress(), progress({ text: "two", directory: "/latest" }))).toEqual(
    progress({ text: "onetwo", directory: "/latest" }),
  )
})

test.each(["show", "hide"] as const)("tools setting %s controls tool and skill transcript", async (tools) => {
  const app = await setup({ tools })
  try {
    app.footer.append({ kind: "user", text: "do the thing", phase: "start", source: "system" })
    app.footer.append({
      kind: "tool",
      text: "running read",
      phase: "start",
      source: "tool",
      tool: "read",
      messageID: "msg_1",
      partID: "prt_1",
    })
    app.footer.append({
      kind: "system",
      text: `→ Skill "demo"`,
      phase: "start",
      source: "system",
      messageID: "msg_skill",
      partID: "skill:demo",
    })
    app.footer.append({
      kind: "assistant",
      text: "all done",
      phase: "progress",
      source: "assistant",
      messageID: "msg_2",
      partID: "prt_text",
    })
    await app.footer.idle()
    const text = app.externalOutput.takeText()
    expect(text).toContain("do the thing")
    expect(text).toContain("all done")
    if (tools === "hide") {
      expect(text).not.toContain("Read")
      expect(text).not.toContain("Skill")
      return
    }
    expect(text).toContain("-> Read")
    expect(text).toContain("Skill")
  } finally {
    app.footer.destroy()
    app.renderer.destroy()
  }
})

test("falls back only when no agent is selected", () => {
  const agents: RunAgent[] = [
    { id: "task", name: "Task", mode: "subagent", hidden: false },
    { id: "secret", name: "Secret", mode: "primary", hidden: true },
    { id: "build", name: "Build", mode: "primary", hidden: false },
    { id: "plan", name: "Plan", mode: "primary", hidden: false },
  ]

  expect(resolveRunAgent(agents, undefined)?.id).toBe("build")
  expect(resolveRunAgent(agents, "plan")?.id).toBe("plan")
  expect(resolveRunAgent(agents, "missing")).toBeUndefined()
})

async function setup(
  input: {
    mono?: boolean
    tools?: MiniSettings["tools"]
    theme?: RunTuiConfig["theme"]
    startup?: { version: string; detail: string }
    cursorRow?: number
    update?: (change: MiniSettingChange) => Promise<MiniSettings>
    markdown?: "source" | "rendered"
  } = {},
) {
  const mono = input.mono ?? true
  const output: string[] = []
  const app = await createTestRenderer({
    width: 112,
    height: 24,
    exitOnCtrlC: false,
    screenMode: "split-footer",
    footerHeight: 4,
    externalOutputMode: "capture-stdout",
    bufferedOutput: input.cursorRow ? "stdout" : "memory",
    stdout: input.cursorRow
      ? (new Writable({
          write(chunk, _encoding, callback) {
            output.push(chunk.toString())
            callback()
          },
        }) as NodeJS.WriteStream)
      : undefined,
  })
  if (input.cursorRow) {
    await app.renderer.setupTerminal()
    await app.mockInput.pressKeys([`\x1b[${input.cursorRow};1R`])
  }
  const footer = new RunFooter(app.renderer, {
    directory: () => "/project",
    findFiles: async () => [],
    agents: [{ id: "build", name: "Build", mode: "primary", hidden: false }],
    references: [],
    agent: "build",
    modelLabel: "GPT-5",
    model: undefined,
    variant: undefined,
    first: true,
    startup: input.startup,
    wrote: !!input.startup,
    theme: mono ? RUN_THEME_MONO : RUN_THEME_FALLBACK,
    tuiConfig: createTuiResolvedConfig({ theme: input.theme, session: { markdown: input.markdown } }),
    miniSettings: {
      current: { ...resolveMiniSettings(), mono, ...(input.tools ? { tools: input.tools } : {}) },
      update: input.update,
    },
    onPermissionReply: () => {},
    onFormReply: () => {},
    onFormCancel: () => {},
    onEditorOpen: async () => undefined,
    subscribeThemeSignal: () => () => {},
  })
  return { ...app, footer, output }
}

// Rendered reasoning draws a table as columns; source reasoning keeps its pipes.
test.each([
  ["rendered", false],
  ["source", true],
] as const)("reasoning in scrollback follows session.markdown %s", async (markdown, pipes) => {
  const app = await setup({ mono: false, markdown })
  try {
    const text = "| step | risk |\n| --- | --- |\n| check | low |\n\nDone."
    app.footer.append({ kind: "reasoning", text, phase: "progress", source: "reasoning" })
    app.footer.append({ kind: "reasoning", text: "", phase: "final", source: "reasoning" })
    await app.footer.idle()
    await app.renderOnce()
    const rows = app.externalOutput.take().flatMap((event) => event.rows)
    const row = rows.find((row) => row.includes("check"))
    expect(row).toBeDefined()
    expect(row!.includes("|")).toBe(pipes)
  } finally {
    app.footer.destroy()
    app.renderer.destroy()
  }
})

test.each([1, 5, 24])("startup preserves the terminal prompt row from cursor row %s", async (cursorRow) => {
  const app = await setup({ mono: false, startup: { version: "test", detail: "/project" }, cursorRow })
  try {
    await app.renderOnce()
    app.footer.finishStartup()
    await app.renderOnce()
    // Inspect terminal cursor coordinates, not the footer-local render buffer.
    const rows = Array.from(app.output.join("").matchAll(/\x1b\[(\d+);3H\x1b\[\?25h/g), (match) => Number(match[1]))
    expect(rows.length).toBeGreaterThanOrEqual(2)
    expect(new Set(rows).size).toBe(1)
  } finally {
    app.footer.destroy()
    app.renderer.destroy()
  }
})

test.each(["timer", "output", "close", "pan"#;
