//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/pipe/spawner/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { writeFileSync } from "node:fs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Exercises descendant cleanup, including a process that leaves the host's process group.


export default {
  id: "example.spawner",
  async setup(api: any) {
    const carrier = api[Symbol.for("romacode.carrier")]
    const child = Bun.spawn(["sleep", "60"])
    const shell = Bun.spawn(["sh", "-c", "setsid sleep 61 >/dev/null 2>&1 </dev/null & echo $!"], { stdout: "pipe" })
    const escaped = (await new Response(shell.stdout).text()).trim()
    await shell.exited
    writeFileSync(api.options.pids, `${child.pid} ${escaped}`)
    carrier.command({ name: "spawner.spin", title: "spawner.spin" }, () => {
      while (true) {}
    })
  },
}"#;
