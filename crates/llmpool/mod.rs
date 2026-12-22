// Package root for `llmpool` - replaces Go's `package llmpool` clause.

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.
// Cross-module links kept under the original `crate::…` paths:
#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(clippy::all)]
#![allow(unused_attributes)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_parens)]
#![allow(path_statements)]
#![allow(unreachable_patterns)]
#![allow(unused_braces)]
#![allow(unused_labels)]
#![allow(unused_must_use)]
pub use romacode_db::db as db;

// The engine-wide types (`crate::Ctx`, `crate::RomaError`, `crate::Result`).
pub use romacode_roma::{Ctx, Result, RomaError};

// The package root, kept at its original path depth (`crate::llmpool::…`) so the
// moved files compile with their original links.
pub mod llmpool {
    #[path = "health.rs"] pub mod health;
    #[path = "pool.rs"] pub mod pool;
}
