//! rtools category library: `ns` tools callable in-process.
//!
//! The `ns` binary is a thin clap front-end over [`run`].

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

pub const VERSION: &str = "0.1.0";

pub mod roster;
pub mod tools_ns_a;
pub mod tools_ns_b;
pub mod tool;

pub use roster::TOOLS;
pub use tool::run;

/// The crate name in the rtools suite (`rtools-cat-ns`).
pub const CATEGORY: &str = "ns";
