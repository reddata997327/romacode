//! Rust counterpart of the TypeScript module `romacode/packages/util/src/global.ts`.
//!
//! Original imports:
//!   import path from "path"
//!   import fs from "fs"
//!   import os from "os"
//!   import { Context, Effect, Layer } from "effect"
//!   // XDG on runtimes with a home directory; one tmp-rooted directory on workerd.
//!   import { roots } from "#global-roots"
//!   import { Flock } from "./flock.js"
//!   import { makeGlobalNode } from "./effect/app-node.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::env;
use std::fs;
use std::path::{Path as StdPath, PathBuf};

/// The application name used to derive global roots. The original constant is
/// `romacode`; this mirror repo uses its own identity.
const APP: &str = "romacode";

/// `Global.Interface` - the resolved global directory layout.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub home: String,
    pub data: String,
    pub cache: String,
    pub config: String,
    pub state: String,
    pub tmp: String,
    pub bin: String,
    pub log: String,
    pub repos: String,
}

/// `Global.Path` - the module-level default paths. `home` resolves through
/// `ROMACODE_TEST_HOME` (mirrored here as `ROMACODE_TEST_HOME`), then the OS
/// home directory.
pub struct Path;

impl Path {
    pub fn home() -> String {
        env::var("ROMACODE_TEST_HOME")
            .or_else(|_| env::var("ROMACODE_TEST_HOME"))
            .unwrap_or_else(|_| {
                dirs_home().unwrap_or_else(|| env::temp_dir().to_string_lossy().into_owned())
            })
    }

    pub fn data() -> String {
        roots().data
    }

    pub fn bin() -> String {
        path_join(&roots().cache, "bin")
    }

    pub fn log() -> String {
        path_join(&roots().data, "log")
    }

    pub fn repos() -> String {
        path_join(&roots().data, "repos")
    }

    pub fn cache() -> String {
        roots().cache
    }

    pub fn config() -> String {
        roots().config
    }

    pub fn state() -> String {
        roots().state
    }

    pub fn tmp() -> String {
        roots().tmp
    }
}

/// `roots(app)` from `#global-roots` (XDG variant), inlined: XDG on runtimes
/// with a home directory; one tmp-rooted directory otherwise.
fn roots() -> Roots {
    let home = Path::home();
    if home.is_empty() {
        let base = env::temp_dir().join(APP);
        return Roots {
            data: base.join("data").to_string_lossy().into_owned(),
            cache: base.join("cache").to_string_lossy().into_owned(),
            config: base.join("config").to_string_lossy().into_owned(),
            state: base.join("state").to_string_lossy().into_owned(),
            tmp: base.join("tmp").to_string_lossy().into_owned(),
        };
    }
    let xdg = |name: &str, fallback: &str| {
        env::var(format!("XDG_{}_HOME", name.to_uppercase()))
            .unwrap_or_else(|_| path_join(&home, fallback))
    };
    let data_home = xdg("data", &format!(".local/share/{APP}"));
    let cache_home = xdg("cache", &format!(".cache/{APP}"));
    let config_home = xdg("config", &format!(".config/{APP}"));
    let state_home = xdg("state", &format!(".local/state/{APP}"));
    let tmp_base = env::temp_dir().join(APP);
    Roots {
        data: data_home,
        cache: cache_home,
        config: config_home,
        state: state_home,
        tmp: tmp_base.to_string_lossy().into_owned(),
    }
}

struct Roots {
    data: String,
    cache: String,
    config: String,
    state: String,
    tmp: String,
}

fn dirs_home() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        env::var("USERPROFILE").ok()
    }
    #[cfg(not(target_os = "windows"))]
    {
        env::var("HOME").ok()
    }
}

fn path_join(base: &str, rest: &str) -> String {
    StdPath::new(base).join(rest).to_string_lossy().into_owned()
}

/// `Global.make(input)` - build the interface from the module paths,
/// preferring supplied values (the acquired service canonicalizes default
/// tmp; use it instead of `Path::tmp` for path comparisons).
pub fn make(input: Option<PartialInterface>) -> Interface {
    let partial = input.unwrap_or_default();
    let defaults = Interface {
        home: Path::home(),
        data: Path::data(),
        cache: Path::cache(),
        config: Path::config(),
        state: Path::state(),
        tmp: partial.tmp.clone().unwrap_or_else(Path::tmp),
        bin: Path::bin(),
        log: Path::log(),
        repos: Path::repos(),
    };
    Interface {
        home: partial.home.unwrap_or(defaults.home),
        data: partial.data.unwrap_or(defaults.data),
        cache: partial.cache.unwrap_or(defaults.cache),
        config: partial.config.unwrap_or(defaults.config),
        state: partial.state.unwrap_or(defaults.state),
        tmp: partial.tmp.unwrap_or(defaults.tmp),
        bin: partial.bin.unwrap_or(defaults.bin),
        log: partial.log.unwrap_or(defaults.log),
        repos: partial.repos.unwrap_or(defaults.repos),
    }
}

/// `Partial<Interface>`.
#[derive(Debug, Clone, Default)]
pub struct PartialInterface {
    pub home: Option<String>,
    pub data: Option<String>,
    pub cache: Option<String>,
    pub config: Option<String>,
    pub state: Option<String>,
    pub tmp: Option<String>,
    pub bin: Option<String>,
    pub log: Option<String>,
    pub repos: Option<String>,
}

/// `acquire(input)` - realize the service: create every directory and
/// canonicalize `tmp` through a filesystem realpath when possible.
pub fn acquire(input: PartialInterface) -> std::io::Result<Interface> {
    let service = make(Some(input.clone()));
    for directory in [&service.data, &service.config, &service.state, &service.log, &service.bin, &service.repos, &service.tmp] {
        fs::create_dir_all(directory)?;
    }
    let canonical_tmp = match fs::canonicalize(&service.tmp) {
        Ok(real) => real.to_string_lossy().into_owned(),
        Err(_) => service.tmp.clone(),
    };
    Ok(Interface {
        tmp: input.tmp.unwrap_or(canonical_tmp),
        ..service
    })
}

/// The default layer: `acquire({ config: process.env.ROMACODE_CONFIG_DIR ?? Path.config })`.
pub fn layer() -> std::io::Result<Interface> {
    let config = env::var("ROMACODE_CONFIG_DIR").unwrap_or_else(|_| Path::config());
    acquire(PartialInterface {
        config: Some(config),
        ..PartialInterface::default()
    })
}

/// `layerWith(input)`.
pub fn layer_with(input: PartialInterface) -> std::io::Result<Interface> {
    acquire(input)
}
