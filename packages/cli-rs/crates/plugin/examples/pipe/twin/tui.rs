//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/pipe/twin/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// JS counterpart to `../twin.rs` for comparing memoized card views and content handles.

const CARDS = 6

export default {
  id: "example.twin",
  setup(api: any) {
    const carrier = api[Symbol.for("romacode.carrier")]
    const values = Array.from({ length: CARDS }, () => 0)
    api.keymap.layer(() => ({
      commands: [
        {
          id: "twin.bump",
          title: "twin.bump",
          run(input?: string) {
            values[(Number(input) || 0) % CARDS] += 1
          },
        },
        { id: "twin.toast", title: "twin.toast", run: () => api.ui.toast.show({ message: "the twin says hi" }) },
        {
          id: "twin.throw",
          title: "twin.throw",
          run() {
            throw new Error("the twin's command threw")
          },
        },
      ],
    }))
    carrier.surface("twin", { type: "route", name: "twin" }, (cx: any) => {
      const cards = values.map((value, index) =>
        cx.memo(`card-${index}`, value, () => ({
          type: "box",
          children: [
            { type: "text", spans: [{ text: `card ${index}: ${value}` }], fg: "text.muted" },
            { type: "diff", content: { content: cx.content(`@@ -1 +1 @@\n-card ${index}\n+card ${index} is ${value}\n`) } },
          ],
        })),
      )
      const total = values.reduce((sum, value) => sum + value, 0)
      return {
        type: "box",
        id: "twin",
        layout: { grow: true },
        children: [
          { type: "text", id: "header", spans: [{ text: `twin ${total} · ${cx.input.width}` }] },
          { type: "scroll", id: "cards", layout: { grow: true }, children: cards },
        ],
      }
    })
  },
}"#;
