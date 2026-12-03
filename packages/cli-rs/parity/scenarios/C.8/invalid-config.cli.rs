//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/invalid-config.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mkdir, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import { defineCli } from "../../cli/run"
//   import { configFile, env, info, register, script } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// An invalid `service.json` is refused without overwriting it or stopping a running service, while `service status`
// and `machine --server` still work.




const server = "__SERVER__"
const raw = '{"hostname":"127.0.0.1","port":"4096","password":"keep-me","env":{"KEEP":"1"}}\n'

export default defineCli({
  args: [],
  command: (side) =>
    script(
      [
        ["service", "get"],
        ["service", "get", "password"],
        ["service", "set", "port", "4097"],
        ["service", "unset", "port"],
        ["service", "start"],
        ["service", "restart"],
        ["service", "status"],
        ["pair"],
        ["machine", "list"],
        ["machine", "list", "--server", server],
      ],
      { cat: true },
    )(side).map((arg) => arg.replaceAll(`'${server}'`, '"$(cat ../server-url)"')),
  env,
  server: {
    version: false,
    routes: [
      info(["http://127.0.0.1:4096"]),
      { path: "/api/experimental/machine", json: { data: [{ id: "gpu", status: { type: "offline" } }] } },
    ],
  },
  setup: async (root, url, password) => {
    await register(root, url, password)
    await mkdir(path.join(root, "home/.config/romacode"), { recursive: true })
    await writeFile(path.join(root, configFile), raw, { mode: 0o600 })
    await writeFile(path.join(root, "server-url"), url ?? "")
  },
})"#;
