//! Rust counterpart of the TypeScript module `romacode/packages/lab/playwright/test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import base, { expect } from "@playwright/test"
//   import type { Locator } from "@playwright/test"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sourceURL_SOURCE: &str = r#"(url: URL) => `/@fs${url.pathname}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const test_SOURCE: &str = r#"base.extend<{
  mount: (
    id: string,
    options?: { args?: Record<string, string | boolean>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { expect }

/**
 * The dev server URL of a source module, in the form Vite rewrites imports to. A different spelling, such as
 * `/@fs//Users/...`, loads a second instance of the module, whose contexts the rest of the page never provides.
 */
 globals?: Record<string, string> },
  ) => Promise<Locator>
}>({
  mount: async ({ page }, use) => {
    await use(async (id, options) => {
      const query = new URLSearchParams({ id })
      if (options?.args) {
        query.set(
          "args",
          Object.entries(options.args)
            .map(([key, value]) => `${key}:${value}`)
            .join(";"),
        )
      }
      if (options?.globals) {
        query.set(
          "globals",
          Object.entries(options.globals)
            .map(([key, value]) => `${key}:${value}`)
            .join(";"),
        )
      }
      await page.goto(`/?${query}`)
      const root = page.locator("#lab-root")
      await expect(root).toBeVisible({ timeout: 30_000 })
      return root
    })
  },
})"#;
