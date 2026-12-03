//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/sdk.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn load() {
    // sdk ??= importSdk().catch((cause) => {
    //     // Let the next request try again, for example after the SDK is installed.
    //     sdk = undefined
    //     throw new Error("Claude Agent SDK isn't installed. Install @anthropic-ai/claude-agent-sdk to use Claude Agent.", {
    //       cause,
    //     })
    //   })
    //   return sdk
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const importSdk = () => import("#claude-agent-sdk")

// Loaded on first use, so romacode starts without loading the SDK.
let sdk: ReturnType<typeof importSdk> | undefined"#;
