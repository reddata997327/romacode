//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/blocker.responsive.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { BoxRenderable, RGBA, ScrollBoxRenderable, TextRenderable, type Renderable } from "@romatui/core"
//   import { createTestRenderer } from "@romatui/core/testing"
//   import { testRender } from "@romatui/solid"
//   import { Keymap } from "../../src/context/keymap"
//   import { RunFooter } from "../../src/mini/footer"
//   import { RunFormBody } from "../../src/mini/footer.form"
//   import { RunPermissionBody } from "../../src/mini/footer.permission"
//   import { RunFooterSubagentBody } from "../../src/mini/footer.subagent"
//   import { createFormBodyState } from "../../src/mini/form.shared"
//   import { RUN_THEME_FALLBACK, RUN_THEME_MONO } from "../../src/mini/theme"
//   import type { FormReply, MiniFormRequest, MiniPermissionRequest, PermissionReply } from "../../src/mini/types"
//   import { createTuiResolvedConfig } from "../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */













const permission: MiniPermissionRequest = {
  id: "per_responsive",
  sessionID: "ses_responsive",
  action: "shell",
  resources: ["rm -rf /project/build/cache"],
  save: ["/project/build/*", "/project/private/GRANT_SENTINEL"],
}
const form: MiniFormRequest = {
  id: "frm_responsive",
  sessionID: "ses_responsive",
  title: "Deployment",
  fields: [
    {
      key: "target",
      type: "string",
      title: "Target",
      required: true,
      options: Array.from({ length: 12 }, (_, index) => ({
        value: `target-${index + 1}`,
        label: `Target ${index + 1}`,
        description: `Environment ${index + 1}`,
      })),
    },
  ],
}

function descendants(root: Renderable): Renderable[] {
  return root.getChildren().flatMap((child) => [child, ...descendants(child)])
}

async function settle(app: Pick<Awaited<ReturnType<typeof testRender>>, "renderOnce">) {
  await app.renderOnce()
  await Bun.sleep(0)
  await app.renderOnce()
  await app.renderOnce()
}

async function renderForm(request: MiniFormRequest, width = 80, height = 20) {
  const replies: FormReply[] = []
  const app = await testRender(
    () => (
      <RunFormBody
        request={request}
        theme={RUN_THEME_FALLBACK.footer}
        onReply={(reply) => {
          replies.push(reply)
        }}
        onCancel={() => {}}
      />
    ),
    { width, height, kittyKeyboard: true },
  )
  return { ...app, replies }
}

test("roomy question forms retain the established spacing and inline descriptions", async () => {
  const app = await renderForm({
    ...form,
    title: "Questions",
    fields: [
      {
        key: "layout",
        type: "string",
        title: "Layout",
        description: "Which footer view?",
        options: [
          { value: "form", label: "Form", description: "Inspect canonical form" },
          { value: "prompt", label: "Prompt", description: "Return to composer" },
        ],
      },
      { key: "extra", type: "boolean", title: "Extra checks" },
    ],
  })
  try {
    await settle(app)
    for (const [text, x, y] of [
      ["Questions", 4, 1],
      ["1/2", 14, 1],
      ["Which footer view?", 2, 3],
      ["Form", 5, 5],
      ["Inspect canonical form", 10, 5],
    ] as const) {
      const node = descendants(app.renderer.root).find(
        (node) => node instanceof TextRenderable && node.plainText === text,
      )!
      expect({ text, x: node.x, y: node.y }).toEqual({ text, x, y })
    }
    expect(app.captureCharFrame().split("\n")[18]).toContain("↑↓ select   enter choose   tab next   esc dismiss")
  } finally {
    app.renderer.destroy()
  }
})

test.each([16, 24, 40])(
  "complete questions and distinct option details remain readable at %i columns",
  async (width) => {
    const content = (app: Awaited<ReturnType<typeof renderForm>>) =>
      app
        .captureCharFrame()
        .split("\n")
        .map((row) => row.slice(0, width - 1))
        .join(" ")
        .replace(/\s+/g, " ")
    const title = "Delete production database permanently?"
    const app = await renderForm({ ...form, fields: [{ key: "yes", type: "boolean", title }] }, width, 8)
    try {
      await settle(app)
      app.mockInput.pressKey("\x1b[5~")
      await settle(app)
      expect(content(app)).toContain(title)
      expect(app.replies).toEqual([])
    } finally {
      app.renderer.destroy()
    }
    const options = await renderForm(
      {
        ...form,
        fields: [
          {
            key: "target",
            type: "string",
            title: "Target",
            options: [
              { value: "stage", label: "Deploy api service to staging", description: "STAGING database" },
              { value: "prod", label: "Deploy api service to production", description: "PRODUCTION database" },
            ],
          },
        ],
      },
      width,
      12,
    )
    try {
      await settle(options)
      expect(content(options)).toContain("Deploy api service to staging")
      expect(content(options)).toContain("STAGING database")
      options.mockInput.pressArrow("down")
      await settle(options)
      expect(content(options)).toContain("Deploy api service to production")
      expect(content(options)).toContain("PRODUCTION database")
      options.mockInput.pressEnter()
      await settle(options)
      expect(options.replies[0]?.answer).toEqual({ target: "prod" })
    } finally {
      options.renderer.destroy()
    }
  },
)

test("advancing fields reveals the new choice without a second Enter", async () => {
  const app = await renderForm(
    {
      ...form,
      fields: [
        { key: "confirm", type: "boolean", title: "Continue?" },
        {
          key: "target",
          type: "string",
          title: "Target",
          description: "Select your preferred destination for this deployment and double-check it carefully.",
          options: [
            { value: "b0", label: "B0" },
            { value: "b1", label: "B1" },
          ],
        },
      ],
    },
    16,
    8,
  )
  try {
    await settle(app)
    app.mockInput.pressEnter()
    await settle(app)
    expect(app.captureCharFrame()).toContain("B0")
    expect(app.replies).toEqual([])
    app.mockInput.pressEnter()
    await settle(app)
    expect(app.captureCharFrame()).toContain("Review")
  } finally {
    app.renderer.destroy()
  }
})

test("roomy permission prompts retain their header and padded action bar", async () => {
  const app = await testRender(
    () => (
      <RunPermissionBody
        request={permission}
        theme={RUN_THEME_FALLBACK.footer}
        block={RUN_THEME_FALLBACK.block}
        onReply={() => {}}
      />
    ),
    { width: 112, height: 20 },
  )
  try {
    await settle(app)
    const nodes = descendants(app.renderer.root).filter(
      (node): node is TextRenderable => node instanceof TextRenderable,
    )
    const title = nodes.find((node) => node.plainText.includes("Permission require"#;
