//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/index.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { ensurePluginRuntime } from "@romacode/plugin/runtime"
//!   import { NodeRuntime, NodeServices } from "@effect/platform-node"
//!   import { Cause, Effect } from "effect"
//!   import { defaultTeardown, getErrorReported } from "effect/Runtime"
//!   import { Commands } from "./commands/commands"
//!   import { Runtime } from "./framework/runtime"
//!   import { Observability } from "@romacode/util/observability"
//!   import { Updater } from "./services/updater"
//!   import { ROMACODE_ARTIFACT, ROMACODE_CHANNEL, ROMACODE_LOCAL, ROMACODE_VERSION } from "./version"
//!   import { LayerNode } from "@romacode/util/effect/layer-node"
//!   import { Global } from "@romacode/util/global"
//!   import { AppProcess } from "@romacode/util/process"
//!   import { Config } from "./config"
//!   import { Npm } from "@romacode/util/npm"
//!   import { EffectFlock } from "@romacode/util/effect-flock"
//!   import { Heap } from "./heap"
//!   import { CpuProfile } from "./cpu-profile"
//!   import { ShutdownDeadline } from "./shutdown-deadline"
//!
//! The Effect runtime plumbing (layers, runMain teardown) is runtime-bound.
//! The port implements the portable prologue faithfully — proxy merge,
//! askpass delegation, secret redaction of logged arguments, the handler
//! table, and the SIGTERM exit-code mapping — and summarizes the runtime
//! wiring in comments.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Handler module specifiers, nested exactly like the `Runtime.handlers`
/// table (lazy `import()` calls in the original).
pub mod handlers {
    pub const ROOT_DEFAULT: &str = "commands/handlers/default";
    pub const UPGRADE: &str = "commands/handlers/upgrade";
    pub const UNINSTALL: &str = "commands/handlers/uninstall";
    pub const ACP: &str = "commands/handlers/acp";
    pub const API: &str = "commands/handlers/api";
    pub const DEBUG_AGENTS: &str = "commands/handlers/debug/agents";
    pub const DEBUG_CONFIG: &str = "commands/handlers/debug/config";
    pub const DEBUG_HEAP_DUMP: &str = "commands/handlers/debug/heap-dump";
    pub const DEBUG_PATHS: &str = "commands/handlers/debug/paths";
    pub const MCP_LIST: &str = "commands/handlers/mcp/list";
    pub const MCP_ADD: &str = "commands/handlers/mcp/add";
    pub const PLUGIN_LIST: &str = "commands/handlers/plugin/list";
    pub const PLUGIN_ADD: &str = "commands/handlers/plugin/add";
    pub const PLUGIN_CHECK: &str = "commands/handlers/plugin/check";
    pub const PLUGIN_UPDATE: &str = "commands/handlers/plugin/update";
    pub const PLUGIN_REMOVE: &str = "commands/handlers/plugin/remove";
    pub const MODELS: &str = "commands/handlers/models";
    pub const STATS: &str = "commands/handlers/stats";
    pub const MINI: &str = "commands/handlers/mini";
    pub const RUN: &str = "commands/handlers/run";
    pub const MACHINE_ADD: &str = "commands/handlers/machine/add";
    pub const MACHINE_LIST: &str = "commands/handlers/machine/list";
    pub const MACHINE_REMOVE: &str = "commands/handlers/machine/remove";
    pub const MACHINE_UPDATE: &str = "commands/handlers/machine/update";
    pub const PAIR: &str = "commands/handlers/pair";
    pub const RELOAD: &str = "commands/handlers/reload";
    pub const SESSION_LIST: &str = "commands/handlers/session/list";
    pub const SESSION_DELETE: &str = "commands/handlers/session/delete";
    pub const SESSION_EXPORT: &str = "commands/handlers/session/export";
    pub const SESSION_IMPORT: &str = "commands/handlers/session/import";
    pub const SERVICE_START: &str = "commands/handlers/service/start";
    pub const SERVICE_RESTART: &str = "commands/handlers/service/restart";
    pub const SERVICE_STATUS: &str = "commands/handlers/service/status";
    pub const SERVICE_STOP: &str = "commands/handlers/service/stop";
    pub const SERVICE_GET: &str = "commands/handlers/service/get";
    pub const SERVICE_SET: &str = "commands/handlers/service/set";
    pub const SERVICE_UNSET: &str = "commands/handlers/service/unset";
    pub const SERVE: &str = "commands/handlers/serve";
}

/// Merged no-proxy list: the existing `NO_PROXY` / `no_proxy` values plus
/// loopback, deduplicated. Bun reads lowercase `no_proxy` alone whenever it
/// is set, so both spellings get the same merged list.
pub fn no_proxy(existing_upper: Option<&str>, existing_lower: Option<&str>) -> String {
    let mut seen: Vec<String> = Vec::new();
    for value in [existing_upper, existing_lower, Some("127.0.0.1,localhost,::1")] {
        let value = value.unwrap_or("");
        for entry in value.split(',') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            if !seen.iter().any(|candidate| candidate == entry) {
                seen.push(entry.to_string());
            }
        }
    }
    seen.join(",")
}

/// Applies the merged no-proxy list to both spellings of the variable.
pub fn apply_no_proxy() {
    let upper = std::env::var("NO_PROXY").ok();
    let lower = std::env::var("no_proxy").ok();
    let merged = no_proxy(upper.as_deref(), lower.as_deref());
    std::env::set_var("NO_PROXY", &merged);
    std::env::set_var("no_proxy", &merged);
}

/// `loggedArgs`: `service set <key> <value>` and `service set env <name>
/// <value>` carry secrets such as the password or a provider key, so values
/// after the pair are masked. Flags and their values may come first, so the
/// pair is found anywhere.
pub fn logged_args(args: &[String]) -> Vec<String> {
    let set = args.windows(2).position(|window| window[0] == "service" && window[1] == "set");
    let kept = match set {
        None => args.len(),
        Some(index) => index + if args.get(index + 2).map(|s| s.as_str()) == Some("env") { 4 } else { 3 },
    };
    args.iter()
        .enumerate()
        .map(|(index, arg)| if index < kept { arg.clone() } else { "<redacted>".to_string() })
        .collect()
}

/// `runMain` reports every signal interruption as 130; a remembered SIGTERM
/// makes the exit code 143 instead.
pub const SIGNAL_INTERRUPT_EXIT: i32 = 130;
pub const SIGTERM_EXIT: i32 = 143;

pub fn teardown_status(code: i32, terminated_sigterm: bool, process_exit_code: Option<i32>) -> i32 {
    if code == 0 {
        process_exit_code.unwrap_or(0)
    } else if code == SIGNAL_INTERRUPT_EXIT && terminated_sigterm {
        SIGTERM_EXIT
    } else {
        code
    }
}

/// The askpass delegation branch: `ROMACODE_SSH_ASKPASS_PORT` present means
/// this process is the SSH_ASKPASS helper; run it and exit with its status.
pub fn maybe_run_askpass() -> Option<i32> {
    match std::env::var("ROMACODE_SSH_ASKPASS_PORT") {
        Ok(port) if !port.is_empty() => Some(crate::ssh_askpass::run()),
        _ => None,
    }
}

/// The main pipeline. The Effect layers (Config, Updater, Observability,
/// NodeServices, scoped finalizers) and the `cli starting` structured log
/// are summarized; every portable step runs in order.
pub fn main() -> i32 {
    apply_no_proxy();
    // ensurePluginRuntime() had no Rust counterpart (plugin runtime is
    // runtime-bound); a real port would initialize it here.

    if let Some(status) = maybe_run_askpass() {
        return status;
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    let logged = logged_args(&args);

    // Effect.gen body: install Heap.listen, CpuProfile.listen and the
    // shutdown deadline, remember SIGTERM for the 143 mapping, log
    // "cli starting" with {version, channel, local, args: logged}, then
    // dispatch through Runtime.run(Commands, Handlers, {version}).
    let _heap = crate::heap::listen();
    let _cpu = crate::cpu_profile::listen();
    let _deadline = crate::shutdown_deadline::install(crate::shutdown_deadline::DEADLINE);
    eprintln!(
        "cli starting version={} channel={} local={} args={:?}",
        crate::version::ROMACODE_VERSION,
        crate::version::ROMACODE_CHANNEL,
        crate::version::ROMACODE_LOCAL,
        logged
    );

    // Fatal causes were written to stderr (not stdout) because the desktop
    // and Service.ensure only capture stderr from `serve --service`.
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn redaction_keeps_prefix_masks_tail() {
        let logged = logged_args(&args(&["service", "set", "password", "hunter2"]));
        assert_eq!(logged, args(&["service", "set", "password", "<redacted>"]));
        let logged = logged_args(&args(&["service", "set", "env", "NAME", "hunter2"]));
        assert_eq!(logged, args(&["service", "set", "env", "NAME", "<redacted>"]));
        let logged = logged_args(&args(&["--port", "4096", "serve"]));
        assert_eq!(logged, args(&["--port", "4096", "serve"]));
    }

    #[test]
    fn no_proxy_merges_and_dedupes() {
        assert_eq!(
            no_proxy(Some("127.0.0.1,example.com"), Some("example.com,localhost"),),
            "127.0.0.1,example.com,localhost,::1"
        );
        assert_eq!(no_proxy(None, None), "127.0.0.1,localhost,::1");
    }

    #[test]
    fn sigterm_remapped_to_143() {
        assert_eq!(teardown_status(130, true, None), 143);
        assert_eq!(teardown_status(130, false, None), 130);
        assert_eq!(teardown_status(0, true, Some(1)), 1);
        assert_eq!(teardown_status(2, true, Some(7)), 2);
    }
}
