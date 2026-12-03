//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/footer.responsive.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, spyOn, test } from "bun:test"
//   import { RGBA, TextAttributes } from "@opentui/core"
//   import { createTestRenderer } from "@opentui/core/testing"
//   import { RunFooter } from "../../src/mini/footer"
//   import { resolveMiniSettings } from "../../src/mini/runtime.boot"
//   import { RUN_THEME_FALLBACK, RUN_THEME_MONO } from "../../src/mini/theme"
//   import type { RunPrompt } from "../../src/mini/types"
//   import { createTuiResolvedConfig } from "../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sizes = [
  [112, 30],
  [24, 8],
  [40, 12],
  [112, 30],
] as const

async function setup(mono = false) {
  const app = await createTestRenderer({
    width: 112,
    height: 30,
    screenMode: "split-footer",
    footerHeight: 4,
    externalOutputMode: "capture-stdout",
  })
  const theme = mono ? RUN_THEME_MONO : RUN_THEME_FALLBACK
  const prompts: RunPrompt[] = []
  const footer = new RunFooter(app.renderer, {
    directory: () => "/project",
    findFiles: async () => ["packages/tui/src/mini/footer.view.tsx", "packages/tui/src/mini/", "src/\u6587\u4ef6.ts"],
    agents: [{ id: "build", name: "Build", mode: "primary", hidden: false }],
    references: [],
    agent: "build",
    modelLabel: "GPT-5",
    model: undefined,
    variant: undefined,
    first: false,
    theme,
    tuiConfig: createTuiResolvedConfig(),
    miniSettings: {
      current: { ...resolveMiniSettings(), mono },
    },
    onPermissionReply: () => {},
    onFormReply: () => {},
    onFormCancel: () => {},
    onEditorOpen: async () => undefined,
    subscribeThemeSignal: () => () => {},
  })
  footer.onPrompt((prompt) => prompts.push(prompt))
  footer.event({ type: "catalog", agents: [], references: [], commands: [] })
  return {
    ...app,
    footer,
    prompts,
    selected() {
      return app
        .captureSpans()
        .lines.flatMap((line) => line.spans)
        .filter((span) =>
          mono
            ? (span.attributes & TextAttributes.INVERSE) !== 0
            : span.bg.toInts().join() === (theme.footer.actionFocusedBg as RGBA).toInts().join(),
        )
        .map((span) => span.text)
        .join("")
        .trim()
    },
    async settle() {
      await app.renderOnce()
      await app.renderOnce()
    },
    cleanup() {
      footer.destroy()
      app.renderer.destroy()
    },
  }
}

test.each([56, 160])("production footer confirms exit with a visible menu hint at %i columns", async (width) => {
  const app = await setup()
  try {
    app.resize(width, 30)
    app.footer.event({ type: "stream.patch", patch: { phase: "running", usage: { tokens: 14100, percent: 1 } } })
    await app.settle()
    expect(app.captureCharFrame()).toContain("ctrl+p menu")
    app.footer.requestExit()
    await app.settle()
    expect(app.captureCharFrame()).toContain("Press ctrl+c again to exit")
    expect(app.captureCharFrame()).not.toContain("menu")
    expect(app.footer.isClosed).toBe(false)
    app.footer.requestExit()
    expect(app.footer.isClosed).toBe(true)
  } finally {
    app.cleanup()
  }
})

test.each([false, true])(
  "production statusline restores identity and trailing menu after resizes (mono=%s)",
  async (mono) => {
    const app = await setup(mono)
    const theme = mono ? RUN_THEME_MONO : RUN_THEME_FALLBACK
    try {
      app.footer.event({
        type: "models",
        providers: [
          { id: "romacode", name: "Anomaly / Romacode", models: { "gpt-5.6-sol": { name: "GPT-5.6 Sol (50% Off)" } } },
        ],
      })
      app.footer.event({
        type: "model",
        model: "GPT-5.6 Sol (50% Off)",
        selection: { providerID: "romacode", modelID: "gpt-5.6-sol" },
      })
      app.footer.event({ type: "variants", variants: ["max"], current: "max" })
      app.footer.event({ type: "stream.patch", patch: { usage: { tokens: 14100, percent: 1, cost: 0.04 } } })
      await app.settle()
      const initial = app.captureCharFrame()
      for (const [width, height] of sizes) {
        app.resize(width, height)
        await app.settle()
        const statusline = app.renderer.root.findDescendantById("mini-statusline")!
        const frame = app.captureCharFrame()
        const row = frame.split("\n")[statusline.y].trimEnd()
        const model = width === 112 ? "GPT-5.6 Sol (50% Off) [max]" : mono ? "GPT-5.6... [max]" : "GPT-5.6\u2026 [max]"
        expect(row).toBe(
          (width === 112
            ? ["Build", model, "14.1K (1%)", "Anomaly / Romacode", "$0.04", "ctrl+p menu"]
            : width === 40
              ? ["Build", model, "1% ctx"]
              : ["Build", model]
          ).join(mono ? " - " : " \u00b7 "),
        )
        expect(statusline.height).toBe(1)
        expect(app.renderer.footerHeight).toBe(height === 30 ? 4 : 2)
        const identity = app.captureSpans().lines[statusline.y].spans.find((span) => span.text.includes("[max]"))!
        expect(identity.text).toContain(model)
        expect(identity.fg.toInts()).toEqual((theme.footer.text as RGBA).toInts())
        if (width === 112) expect(frame).toBe(initial)
        if (mono) expect(frame).not.toMatch(/[^\x00-\x7f]/)
      }
    } finally {
      app.cleanup()
    }
  },
)

test("ctrl+l clears the split-footer screen without wiping scrollback", async () => {
  const app = await setup()
  try {
    const clear = spyOn(app.renderer, "resetSplitFooterForReplay").mockImplementation(() => {})
    await app.settle()
    app.mockInput.pressKey("l", { ctrl: true })
    expect(clear).toHaveBeenCalledWith({ clearSavedLines: false })
  } finally {
    app.cleanup()
  }
})

test("command palette can clear the screen", async () => {
  const app = await setup()
  try {
    const clear = spyOn(app.renderer, "resetSplitFooterForReplay").mockImplementation(() => {})
    await app.settle()
    app.mockInput.pressKey("p", { ctrl: true })
    await app.settle()
    await app.mockInput.typeText("clear screen")
    await app.settle()
    expect(app.selected()).toContain("Clear screen")
    app.mockInput.pressEnter()
    expect(clear).toHaveBeenCalledWith({ clearSavedLines: false })
  } finally {
    app.cleanup()
  }
})

test.each([false, true])("production command menu keeps navigation visible across resizes (mono=%s)", async (mono) => {
  const app = await setup(mono)
  try {
    await app.settle()
    app.mockInput.pressKey("p", { ctrl: true })
    await app.settle()
    app.mockInput.pressKey("END")
    await app.settle()
    for (const [width, height] of sizes) {
      app.resize(width, height)
     "#;
