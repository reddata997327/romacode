//! rtools category library: `rc` tools callable in-process.
//!
//! The `rc` binary is a thin clap front-end over [`run`].

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

pub const VERSION: &str = "0.1.0";

pub mod ctsearch;
pub mod dnsresolve;
pub mod roster;
pub mod tool;
pub mod tools_dns;
pub mod tools_osint;
pub mod tools_web;

pub use roster::TOOLS;
pub use tool::run;

/// The crate name in the rtools suite (`rtools-cat-rc`).
pub const CATEGORY: &str = "rc";
