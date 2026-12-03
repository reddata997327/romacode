//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/errors.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct NeedsAuthError {
}

impl NeedsAuthError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidConfigError {
}

impl InvalidConfigError {
}
#[derive(Debug, Clone, Default)]
pub struct ConnectError {
}

impl ConnectError {
}
#[derive(Debug, Clone, Default)]
pub struct SessionExpiredError {
}

impl SessionExpiredError {
}
#[derive(Debug, Clone, Default)]
pub struct SkillMismatchError {
}

impl SkillMismatchError {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Kept free of the MCP SDK so modules that load at startup can match these errors without loading it.

) {}

/** A server's config can't be used as written, so it is never connected or offered for sign-in. */
) {}

) {}

/** A legacy Streamable HTTP server no longer recognizes this connection's session; the lifecycle reconnects. */
) {
  override get message() {
    return `MCP server session expired: ${this.server}`
  }
}

/** A skill file the server served doesn't match its entry: not listed, or a different size, digest or frontmatter. */
) {}"#;
