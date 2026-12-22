// Package root for `egress` - replaces Go's `package egress` clause.

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.

// The engine-wide types (`crate::Ctx`, `crate::RomaError`, `crate::Result`).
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
pub use romacode_roma::{Ctx, Result, RomaError};

// The package root, kept at its original path depth (`crate::egress::…`) so the
// moved files compile with their original links.
pub mod egress {
    #[path = "checkpoint.rs"] pub mod checkpoint;
    #[path = "egress.rs"] pub mod egress;
    #[path = "pace.rs"] pub mod pace;
}
pub mod small_shared;
