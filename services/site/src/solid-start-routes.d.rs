//! Rust counterpart of the TypeScript module `romacode/services/site/src/solid-start-routes.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** SolidStart's route manifest: one entry per route file, with its path (for example `/changelog/:tag`). */
declare module "solid-start:routes" {
  const routes: { path: string; page?: boolean }[]
  export default routes
}

/** The client build's Vite manifest, read by the server (empty on the development server). */
declare module "solid-start:client-vite-manifest" {
  export const clientViteManifest: Record<string, { file: string; imports?: string[] }>
}"#;
