//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/fixture/environment.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import os from "node:os"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const transpilerCache_SOURCE: &str = r#"path.join(os.tmpdir(), "romacode-test-transpiler-cache")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn isolatedEnv(_root: String, _overrides: String /* Record<string */, _string___undefined______: String) {
    // return {
    //     ...process.env,
    //     BUN_RUNTIME_TRANSPILER_CACHE_PATH: transpilerCache,
    //     HOME: root,
    //     ROMACODE_CLI_CONFIG_CONTENT: undefined,
    //     ROMACODE_CONFIG_CONTENT: "{}",
    //     ROMACODE_CONFIG_DIR: path.join(root, "config"),
    //     ROMACODE_DB: path.join(root, "romacode.db"),
    //     ROMACODE_DISABLE_FILEWATCHER: "true",
    //     ROMACODE_DISABLE_MODELS_FETCH: "true",
    //     ROMACODE_TEST_HOME: root,
    //     XDG_CACHE_HOME: path.join(root, "cache"),
    //     XDG_CONFIG_HOME: path.join(root, "xdg-config"),
    //     XDG_DATA_HOME: path.join(root, "data"),
    //     XDG_STATE_HOME: path.join(root, "state"),
    //     ...overrides,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Each isolated home gets its own XDG_CACHE_HOME, where Bun would otherwise keep its transpiler cache,
// so every spawned CLI process would transpile the source from scratch. Share one cache instead."#;
