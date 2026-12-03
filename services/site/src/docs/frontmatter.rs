//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/frontmatter.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { z } from "zod"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const frontmatterSchema_SOURCE: &str = r#"z.object({
  title: z.string(),
  description: z.string().optional(),
  noindex: z.boolean().optional(),
  tableOfContents: z
    .union([
      z.boolean(),
      z.object({
        minHeadingLevel: z.number().int().min(1).max(6).optional(),
        maxHeadingLevel: z.number().int().min(1).max(6).optional(),
      }),
    ])
    .optional(),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Frontmatter = String /* z.infer<typeof frontmatterSchema> */; // original: type Frontmatter = z.infer<typeof frontmatterSchema>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every page's frontmatter, checked when its MDX compiles (vite.ts), so a bad page fails the build."#;
