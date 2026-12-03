//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.0b/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { copyFile, mkdir, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import type { PtyStep } from "../../pty/run"
//   import { parityRoot } from "../../cli/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn install(_root: String, _config: String) {
    // const directory = path.join(root, "home/.config/romacode/plugins/title")
    //   await mkdir(directory, { recursive: true })
    //   for (const file of ["tui.ts", "plugin.toml", "init.ts"]) {
    //     await copyFile(path.join(parityRoot, "plugins/title", file), path.join(directory, file))
    //   }
    //   const configured = { ...config, plugins: ["./plugins/title"] }
    //   await writeFile(path.join(root, "home/.config/romacode/cli.json"), JSON.stringify(configured))
}
pub const home_SOURCE: &str = r#"[
  { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
  { keys: "/p0brun", until: { screen: "Run a program" }, settle: 200, timeout: 30_000 },
  { keys: "\x1b", until: { gone: "Run a program" }, settle: 200 },
  { keys: "\x15", until: { gone: "/p0brun" }, settle: 200 },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns PtyStep[]).
pub fn run(_command: String, _n: f64) {
    // return [
    //     { keys: `/p0brun echo ready-$((${n}+1)); ${command}`, settle: 300 },
    //     { keys: "\r", until: { screen: `ready-${n + 1}` }, timeout: 15_000 },
    //   ]
}
pub const leave_SOURCE: &str = r#"[{ keys: "\x03", until: { exit: true } }]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The P-PTY fixture of P0b's plugin verbs that need a real terminal: one directory under the sandbox's global
// `plugins` directory holds the TS plugin (`parity/plugins/title/tui.ts`) and its romacode-native twin, a script
// plugin (`plugin.toml` and `init.ts`). TS loads the first, Rust the second; each client ignores the other's files.




// Installs the plugin, and writes `cli.json` when `config` is given.


// The home screen, once the Rust plugin's commands are listed.
// Runs `command` through `/p0brun`, which first prints `ready-<n + 1>`, and waits for that: text the command itself
// does not contain, so the composer that shows the command does not match.


// Ctrl+C on the empty prompt: the TUI exits. A second press could land once the terminal is restored, as a SIGINT."#;
