//! rtools category library: `ma` tools callable in-process.
//!
//! The `ma` binary is a thin clap front-end over [`run`].

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

pub const VERSION: &str = "0.1.0";

pub mod roster;
pub mod specs_ma;
pub mod tools_ma;
pub mod tool;

pub use roster::TOOLS;
pub use tool::run;

/// The crate name in the rtools suite (`rtools-cat-ma`).
pub const CATEGORY: &str = "ma";
