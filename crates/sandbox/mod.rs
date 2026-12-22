// Package root for `sandbox` - replaces Go's `package sandbox` clause.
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
pub mod client;
pub mod docker;
pub mod kube;
pub mod kube_client;
pub mod policy;
pub mod proxy;
pub mod runner;
pub mod types;
pub mod validate;

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.
pub use romacode_roma::{Ctx, Result, RomaError};
pub mod sandbox_shared;
