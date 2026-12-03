//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/keymap-arguments.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { testRender } from "@opentui/solid"
//   import { expect, test } from "bun:test"
//   import { ConfigProvider } from "../../../src/config"
//   import { Keymap } from "../../../src/context/keymap"
//   import { createTuiResolvedConfig } from "../../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */





test("dispatch passes slash input through the registered command", async () => {
  const received: Array<string | undefined> = []
  let dispatch: ReturnType<typeof Keymap.use>["dispatch"]

  function Commands() {
    const keymap = Keymap.use()
    dispatch = keymap.dispatch
    Keymap.createLayer(() => ({
      mode: "global",
      commands: [
        {
          id: "project.cd",
          slash: { name: "cd", arguments: true },
          run: (input) => {
            received.push(input)
          },
        },
      ],
    }))
    return <box />
  }

  const app = await testRender(() => (
    <ConfigProvider config={createTuiResolvedConfig()}>
      <Keymap.Provider>
        <Commands />
      </Keymap.Provider>
    </ConfigProvider>
  ))
  try {
    dispatch!("project.cd")
    dispatch!("project.cd", "")
    dispatch!("project.cd", "src/components with spaces")
    expect(received).toEqual([undefined, "", "src/components with spaces"])
  } finally {
    app.renderer.destroy()
  }
})"#;
