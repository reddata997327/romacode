// Package root for `traffic` - replaces Go's `package traffic` clause.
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
pub mod archive;
pub mod ca;
pub mod cakey_other;
pub mod cakey_unix;
pub mod encoding;
pub mod evidence;
pub mod external;
pub mod fts_queue;
pub mod har;
pub mod hookvm; // package traffic/hookvm
pub mod pace;
pub mod raw_tcp;
pub mod raw_udp;
pub mod replay;
pub mod rewrite; // package traffic/rewrite
pub mod rewrite_flow;
pub mod rewrite_hooks;
pub mod socks5;
pub mod socks5_udp;
pub mod stream;
pub mod traffic;
pub mod transparent;
pub mod transparent_linux;
pub mod transparent_other;

// ---- linking (structure split) ------------------------------------------
// The engine-wide types every module file links against (`crate::Ctx`,
// `crate::RomaError`, `crate::Result`) are defined once in the slim roma
// crate and re-exported here, so the moved files compile with their
// original `crate::…` paths.
pub use romacode_roma::{Ctx, Result, RomaError};
pub mod traffic_shared;
