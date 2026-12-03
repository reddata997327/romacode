//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/files.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `-f`: text files go inline in the prompt text, an image and a binary file as data URLs; one file
// is in a subdirectory.


export default defineCli({
  args: ["run", "look", "-f", "notes.md", "-f", "pic.png", "--file", "sub/../data.bin", "-f", "latin.txt"],
  files: {
    "notes.md": "# Notes\nline two\n",
    "pic.png": new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    "data.bin": new Uint8Array([0, 1, 2, 3, 250]),
    "latin.txt": new Uint8Array([0x68, 0xe9, 0x6c, 0x6c, 0x6f]),
    "sub/keep": "",
  },
  server: server({ events: () => textStep("Seen.") }),
})"#;
