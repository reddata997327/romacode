//! Rust counterpart of the TypeScript module `romacode/packages/lab/playwright/test.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "@playwright/test";
//   import type { Locator } from "@playwright/test";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sourceURL_SOURCE: &str = r#"> string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// export const test (no initializer in original)

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { expect };
/**
 * The dev server URL of a source module, in the form Vite rewrites imports to. A different spelling, such as
 * `/@fs//Users/...`, loads a second instance of the module, whose contexts the rest of the page never provides.
 */


        globals?: Record<string, string> | undefined;
    } | undefined) => Promise<Locator>;
}, import("@playwright/test").PlaywrightWorkerArgs & import("@playwright/test").PlaywrightWorkerOptions>;"#;
