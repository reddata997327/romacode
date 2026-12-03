//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/pair-remote.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, only, pairRoute, register, tunnel, writeConfig } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `pair --remote` with remote access already on: no consent and no tunnel setup; the link is the tunnel URL from
// `/api/info` whose host is `<route>.<tunnel hostname>`, with its QR code and no SSH hint.


export default defineCli({
  args: [],
  command: only(["pair", "--remote"]),
  env,
  server: {
    version: false,
    routes: [info(["http://127.0.0.1:4096", "https://0123456789abcdef.t1.opentunnel.test"]), pairRoute],
  },
  setup: async (root, server, password) => {
    await writeConfig(root, { remote: { route: "0123456789abcdef" } })
    await tunnel(root, "t1.opentunnel.test")
    await register(root, server, password)
  },
})"#;
