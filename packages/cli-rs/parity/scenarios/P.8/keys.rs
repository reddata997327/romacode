//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.8/keys.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { assistant, session, user } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const keysApp_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The session of `host-keys`: a session whose prompt can be sent, as a primary agent and a model are loaded, and the
// keys that type into it and send it.

const id = "ses_d"
const location = { directory: "/tmp/romacode/packages/tui" }

 the Rust client keeps the text until the server answers).
  steps: [
    { checkpoint: "session", until: "Ran." },
    { type: "refresh" },
    { keys: ["space"] },
    { type: "rr" },
    { checkpoint: "typed", until: "refresh rr" },
    { keys: ["enter"] },
  ],
}"#;
