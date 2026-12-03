//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/E.16-model-json.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { createModelPreferenceRepository } from "../../../tui/src/model-preference"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-FILE for model.json (E.16): crates/tui/tests/all/models.rs runs this against the state directory the Rust TUI
// writes. `load <state>` prints what the TypeScript client reads; `recent <state> <provider> <model>` adds a
// recent model the way the TypeScript model dialog does, under the same lock.


const [command, state, providerID, modelID] = process.argv.slice(2)
// `bun run parity/fixtures.ts` runs every oracle without arguments; this one writes no fixture.
if (command && state) {
  const repository = createModelPreferenceRepository(path.join(state, "model.json"))
  if (command === "recent") await repository.addRecent({ providerID: providerID!, modelID: modelID! })
  console.log(JSON.stringify(await repository.load()))
}"#;
