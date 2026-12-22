//! rtools category library: `ot` tools callable in-process.
//!
//! The `ot` binary is a thin clap front-end over [`run`].

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

pub const VERSION: &str = "0.1.0";

pub mod roster;
pub mod specs_ot;
pub mod tools_ot;
pub mod tool;

pub use roster::TOOLS;
pub use tool::run;

/// The crate name in the rtools suite (`rtools-cat-ot`).
pub const CATEGORY: &str = "ot";
