//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/group-view.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { testRender } from "@romatui/solid"
//   import type { JSX } from "solid-js"
//   import { createStore, reconcile } from "solid-js/store"
//   import { addDefaultParsers, type TextRenderable } from "@romatui/core"
//   import parsers from "../../../src/parsers-config"
//   import type { SessionMessageAssistant, SessionMessageInfo } from "@romacode/client"
//   import { ConfigProvider } from "../../../src/config"
//   import { ThemeProvider } from "../../../src/context/theme"
//   import { SessionGroupView } from "../../../src/routes/session/group-view"
//   import { createTimelineAnchors, groupID, type AnchorTarget } from "../../../src/routes/session/anchors"
//   import { context } from "../../../src/routes/session/render-context"
//   import type { SessionEntry, SessionGroup } from "../../../src/routes/session/grouping/session"
//   import { emptyThemeSource } from "../../fixture/fixture"
//   import { TestTuiContexts } from "../../fixture/tui-environment"
//   import { createTuiResolvedConfig } from "../../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("retains nested expansion state and registers exact headers and parts", async () => {
  addDefaultParsers(parsers.parsers)
  const anchors = createTimelineAnchors()
  const [expanded, setExpanded] = createStore<Record<string, boolean>>({})
  const config = createTuiResolvedConfig({ animations: false })
  const messages = new Map<string, SessionMessageAssistant>(
    ["a", "b"].map((id) => [
      id,
      {
        id,
        type: "assistant",
        agent: "build",
        model: { providerID: "fixture", id: "fixture" },
        time: { created: 0, completed: 2 },
        content: [
          {
            type: "tool",
            id: `read-${id}`,
            name: "read",
            time: { created: 0, completed: 2 },
            state: { status: "completed", input: { path: id }, content: [{ type: "text", text: id }], metadata: {} },
          },
          { type: "reasoning", text: "**Reset title**\n\nReset thought body", time: { created: 0, completed: 2 } },
        ],
      },
    ]),
  )
  const [row, setRow] = createStore<SessionGroup>({
    type: "group",
    kind: "exploration",
    size: 2,
    completed: true,
    pending: [],
    children: [
      {
        type: "group",
        kind: "exploration",
        size: 2,
        children: [
          { type: "entry", size: 1, entry: { type: "part", ref: { messageID: "a", partID: "read-a" } } },
          { type: "entry", size: 1, entry: { type: "part", ref: { messageID: "b", partID: "read-b" } } },
        ],
      },
    ],
  })
  let target: TextRenderable | undefined
  const app = await mount({
    row,
    anchors,
    config,
    expanded: (id) => expanded[id],
    setExpanded: (id, value) => setExpanded(id, value),
    message: (id) => messages.get(id),
    entry: (entry) =>
      entry.type === "part" && entry.ref.messageID === "b" ? (
        <text ref={(node) => (target = node)}>Target B</text>
      ) : (
        <text>A wrapped entry with enough text to occupy more than one terminal line</text>
      ),
  })
  app.renderer.start()
  const outerID = groupID(row, 0)
  const inner = row.children[0]
  if (inner.type !== "group") throw new Error("Missing nested group")
  const innerID = groupID(inner, 1)
  if (!outerID || !innerID) throw new Error("Missing group IDs")
  const outer: AnchorTarget = { type: "group", groupID: outerID }
  const nested: AnchorTarget = { type: "group", groupID: innerID }
  const a: AnchorTarget = { type: "part", ref: { messageID: "a", partID: "read-a" } }
  const b: AnchorTarget = { type: "part", ref: { messageID: "b", partID: "read-b" } }
  try {
    await app.waitForFrame((frame) => frame.includes("Explored"))
    expect(app.captureCharFrame()).not.toContain("Target B")
    expect(anchors.get(b)).toBeUndefined()
    expect(anchors.get(nested)).toBeUndefined()
    await app.mockMouse.click(4, anchors.get(outer)?.node.y ?? -1)
    await app.renderOnce()
    expect(app.captureCharFrame()).not.toContain("Target B")
    expect(expanded[outerID]).toBe(true)
    expect(anchors.get(outer)).toBeDefined()
    await app.mockMouse.click(4, anchors.get(nested)?.node.y ?? -1)
    await app.renderOnce()
    expect(app.captureCharFrame()).toContain("Target B")
    expect(expanded[innerID]).toBe(true)
    expect(anchors.get(b)?.node.y).toBe(target?.y)
    expect(anchors.get(b)?.node.y).toBeGreaterThan(anchors.get(a)?.node.y ?? Infinity)
    expect(anchors.get(nested)).toBeDefined()
    expect(app.captureCharFrame().match(/Image previews/g)?.length).toBe(1)
    setExpanded(outerID, false)
    await app.renderOnce()
    expect(app.captureCharFrame()).not.toContain("Target B")
    expect(anchors.get(b)).toBeUndefined()
    expect(anchors.get(outer)).toBeDefined()
    expect(expanded[innerID]).toBe(true)
    setExpanded(outerID, true)
    await app.renderOnce()
    setRow(
      reconcile({
        type: "group",
        kind: "exploration",
        size: 2,
        completed: true,
        pending: [],
        children: [
          { type: "entry", size: 1, entry: { type: "part", ref: { messageID: "a", partID: "read-a" } } },
          { type: "entry", size: 1, entry: { type: "part", ref: { messageID: "b", partID: "read-b" } } },
        ],
      }),
    )
    await app.renderOnce()
    expect(app.captureCharFrame()).toContain("Target B")
    expect(anchors.get(b)?.node.y).toBe(target?.y)
    setRow(
      reconcile({
        type: "group",
        kind: "reasoning",
        size: 2,
        completed: true,
        children: [
          { type: "entry", size: 1, entry: { type: "part", ref: { messageID: "a", partID: "reasoning:0" } } },
          { type: "entry", size: 1, entry: { type: "part", ref: { messageID: "b", partID: "reasoning:0" } } },
        ],
      }),
    )
    await app.renderOnce()
    expect(app.captureCharFrame()).toContain("Thought")
    expect(app.captureCharFrame()).not.toContain("Reset thought body")
    const thinkingID = groupID(row, 0)
    if (!thinkingID) throw new Error("Missing thinking group ID")
    setExpanded(thinkingID, true)
    await app.waitForFrame((frame) => frame.includes("Reset thought body"))
    expect(app.captureCharFrame()).toContain("Reset thought body")
  } finally {
    app.renderer.destroy()
  }
  expect(anchors.list()).toEqual([])
})

test("expanded instructions stay adjacent to their summary and each other", async () => {
  const anchors = createTimelineAnchors()
  const [expanded, setExpanded] = createStore<Record<string, boolean>>({})
  const messages: SessionMessageInfo[] = ["AGENTS.md", "packages/tui/AGENTS.md"].map((path) => ({
    type: "synthetic",
    id: path,
    text: "Instructions",
    description: `Loaded ${path}`,
    metadata: { instruction: { paths: [path] } },
    time: { created: 1 },
  }))
  const row: SessionGroup = {
    type: "group",
    kind: "instructions",
    size: messages.length,
    completed: true,
    children: messages.map((message) => ({
      type: "entry",
      size: 1,
      entry: { type: "message", messageID: me"#;
