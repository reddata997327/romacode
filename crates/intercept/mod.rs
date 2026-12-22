// Package root for `intercept` - replaces Go's `package intercept` clause.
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
pub mod alwaysallow_denylist;
pub mod engine_state;
pub mod argv;
pub mod argv_compound;
pub mod assessment_identification;
pub mod closed_judge;
pub mod direct_hop;
pub mod intercept;
pub mod persistence;
pub mod prompt;
pub mod review_context;
pub mod risk;
pub mod runtime_egress;
pub mod stateful_guard;
pub mod target;
pub mod target_dial;
pub mod target_exempt;
pub mod target_extract;
pub mod target_gate;
pub mod target_redirect;
pub mod target_rendered;
pub mod target_request;
pub mod target_resolve;
pub mod trace;

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.
pub use romacode_roma::{Ctx, Result, RomaError};
