//! rtools category library: `bc` tools callable in-process.
//!
//! The `bc` binary is a thin clap front-end over [`run`].

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

pub const VERSION: &str = "0.1.0";

pub mod roster;
pub mod specs_bc;
pub mod tools_bc;
pub mod tool;

pub use roster::TOOLS;
pub use tool::run;

/// The crate name in the rtools suite (`rtools-cat-bc`).
pub const CATEGORY: &str = "bc";
