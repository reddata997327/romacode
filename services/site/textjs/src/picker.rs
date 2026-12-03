//! Rust counterpart of the TypeScript module `romacode/services/site/textjs/src/picker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { initYoga } from "@textjs/core"
//   import { Box, renderToConsole, Select, Text, useInput, type SelectOption } from "@textjs/react"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn pick(_input: Input) {
    // await initYoga({ wasm: new URL(__TEXTJS_YOGA__, import.meta.url) })
    //   return new Promise<string | undefined>((resolve) => {
    //     const done = (value?: string) => {
    //       root.then((app) => app.unmount())
    //       resolve(value)
    //     }
    //     const root = renderToConsole(<Picker {...input} onDone={done} />, {
    //       width: 76,
    //       height: Math.min(input.options.length, 12) + 6,
    //       theme: input.dark ? "romacodeDark" : "geistLight",
    //     })
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// romacode.install.pick(): the install commands and desktop builds as a Text.js list in the
// DevTools console. The site passes the options, so this bundle holds no site data.

// Text.js 1.6 fetches Yoga's WebAssembly instead of carrying it inline; script/build.ts hashes the
// file and defines its name. See src/lite.tsx.
declare const __TEXTJS_YOGA__: string

type Input = { options: SelectOption<string>[]; selected?: string; dark: boolean }



function Picker(props: Input & { onDone: (value?: string) => void }) {
  useInput((event) => {
    if (event.key === "escape") props.onDone()
  })
  return (
    <Box flexDirection="column" paddingX={1} paddingY={1}>
      <Text bold>Install Romacode</Text>
      <Text color="muted">↑ ↓ choose · Enter copies · Esc closes</Text>
      <Box marginTop={1}>
        <Select
          options={props.options}
          value={props.selected}
          limit={12}
          autoFocus
          onChange={(value) => props.onDone(value)}
        />
      </Box>
    </Box>
  )
}"#;
