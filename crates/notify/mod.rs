// Package root for `notify` - replaces Go's `package notify` clause.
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
pub mod channel;
pub mod dingtalk;
pub mod email;
pub mod event;
pub mod feishu;
pub mod filter;
pub mod html;
pub mod http;
pub mod markdown;
pub mod mask;
pub mod notify;
pub mod render;
pub mod slack;
pub mod telegram;
pub mod webhook;
pub mod wecom;

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.
pub use romacode_roma::{Ctx, Result, RomaError};
pub mod notify_shared;
