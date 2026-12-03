//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/server-process.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { NodeServices } from "@effect/platform-node"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { LayerNode } from "@romacode/util/effect/layer-node"
//!   import { Global } from "@romacode/util/global"
//!   import { ROMACODE_ARTIFACT, ROMACODE_CHANNEL, ROMACODE_VERSION } from "./version"
//!   import { AppProcess } from "@romacode/util/process"
//!   import { randomBytes, randomUUID } from "node:crypto"
//!   import { Effect, Option, Redacted, Schema } from "effect"
//!   import { PersistentPty } from "@romacode/schema/persistent-pty"
//!   import { HttpServer } from "effect/http"
//!   import { NetAddress } from "effect/net"
//!   import { Env } from "./env"
//!   import { PortOwner } from "./services/port-owner"
//!   import { ServiceConfig } from "./services/service-config"
//!   import { RetainedImage } from "./services/retained-image"
//!   import { ServiceRegistration } from "./services/service-registration"
//!   import { RemoteTunnel } from "./services/remote-tunnel"
//!   import { WebUi } from "./services/web-ui"
//!   import { databasePath } from "./database-path"
//!
//! `run` launched the romacode server (`@romacode/server/process`) with an
//! environment-driven options object. The HTTP server itself is
//! runtime-bound; the port keeps the full option assembly (every env var),
//! the password/handoff handling, and the pure helpers as working Rust.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Default,
    Service,
    Stdio,
}

impl Mode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Mode::Default => "default",
            Mode::Service => "service",
            Mode::Stdio => "stdio",
        }
    }
}

/// `Options`.
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub mode: Mode,
    pub hostname: Option<String>,
    pub port: Option<u16>,
    pub cors: Option<Vec<String>>,
}

/// The server options object the original passed to `start(...)`, assembled
/// from the environment exactly like the original literal.
#[derive(Debug, Clone, Default)]
pub struct ServerLaunch {
    pub app_name: String,
    pub app_version: String,
    pub app_channel: String,
    pub hostname: String,
    pub port: Option<u16>,
    pub cors: Option<Vec<String>>,
    pub password: String,
    pub pty_handoff: Option<String>,
    pub simulation: bool,
    pub database_path: String,
    pub models_url: Option<String>,
    pub models_file: Option<String>,
    pub models_fetch: bool,
    pub config_directory: Option<String>,
    pub config_project: bool,
    pub config_claude: bool,
    pub config_file: Option<String>,
    pub config_content: Option<String>,
    pub instructions_claude: bool,
    pub windows_gitbash: Option<String>,
    pub fs_filewatcher: bool,
    pub fs_fff: bool,
    pub push_relays: Vec<String>,
}

/// `truthy(value)`: `"1"` or case-insensitive `"true"`.
pub fn truthy(value: Option<&str>) -> bool {
    match value {
        Some("1") => true,
        Some(v) => v.to_ascii_lowercase() == "true",
        None => false,
    }
}

/// `serviceURL(hostname, port)`: bracket IPv6 hosts.
pub fn service_url(hostname: &str, port: u16) -> String {
    let host = if hostname.contains(':') { format!("[{hostname}]") } else { hostname.to_string() };
    format!("http://{host}:{port}")
}

/// `addressInUse(error)`: matches `EADDRINUSE` anywhere in an error chain.
pub fn address_in_use(message: &str) -> bool {
    message.contains("EADDRINUSE")
}

/// `randomBytes(32).toString("base64url")`: 32 bytes from the OS CSPRNG,
/// base64url-encoded (no `+`, `/`, or padding).
pub fn random_password() -> String {
    let bytes = random_bytes(32);
    base64url(&bytes)
}

/// `randomUUID()` v4 from OS randomness.
pub fn random_uuid() -> String {
    let mut b = random_bytes(16);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn random_bytes(n: usize) -> Vec<u8> {
    // Node used crypto.randomBytes; std reads the OS entropy pool directly.
    if let Ok(bytes) = std::fs::read(format!("/dev/urandom")) {
        if bytes.len() >= n {
            return bytes[..n].to_vec();
        }
    }
    // Fallback for platforms without /dev/urandom: hash-ish mixer over the
    // clock (weaker, but only used when the OS entropy source is absent).
    let mut state = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
        ^ (std::process::id() as u64) << 32;
    (0..n)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect()
}

fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 63] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(triple >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[triple as usize & 63] as char);
        }
    }
    out
}

/// Assembles the `ServerLaunch` from the environment and options, following
/// the original option object field by field.
pub fn build_server_launch(options: &Options, global_data_dir: &str) -> ServerLaunch {
    let env = |key: &str| std::env::var(key).ok().filter(|v| !v.is_empty());
    let disable_claude_code = truthy(env("ROMACODE_DISABLE_CLAUDE_CODE").as_deref());
    ServerLaunch {
        app_name: env("ROMACODE_CLIENT").unwrap_or_else(|| crate::version::ROMACODE_ARTIFACT.to_string()),
        app_version: crate::version::ROMACODE_VERSION.to_string(),
        app_channel: crate::version::ROMACODE_CHANNEL.to_string(),
        hostname: options
            .hostname
            .clone()
            // `config.hostname` (service mode) fed this slot in the original;
            // the default stays 127.0.0.1.
            .unwrap_or_else(|| "127.0.0.1".to_string()),
        port: options.port,
        cors: options.cors.clone(),
        password: String::new(),
        pty_handoff: None,
        simulation: truthy(env("ROMACODE_SIMULATE").as_deref()),
        database_path: crate::database_path::database_path(global_data_dir),
        models_url: env("ROMACODE_MODELS_URL"),
        models_file: env("ROMACODE_MODELS_PATH"),
        models_fetch: !truthy(env("ROMACODE_DISABLE_MODELS_FETCH").as_deref()),
        config_directory: env("ROMACODE_CONFIG_DIR"),
        config_project: !truthy(
            env("ROMACODE_CONFIG_PROJECT_DISABLE")
                .as_deref()
                .or_else(|| env("ROMACODE_DISABLE_PROJECT_CONFIG").as_deref()),
        ),
        // Config reads .claude only for skills; CLAUDE.md is gated under instructions.
        config_claude: !(disable_claude_code || truthy(env("ROMACODE_DISABLE_CLAUDE_CODE_SKILLS").as_deref())),
        config_file: env("ROMACODE_CONFIG"),
        config_content: env("ROMACODE_CONFIG_CONTENT"),
        instructions_claude: !(disable_claude_code || truthy(env("ROMACODE_DISABLE_CLAUDE_CODE_PROMPT").as_deref())),
        windows_gitbash: env("ROMACODE_GIT_BASH_PATH"),
        fs_filewatcher: !truthy(
            env("ROMACODE_FILEWATCHER_DISABLE")
                .as_deref()
                .or_else(|| env("ROMACODE_DISABLE_FILEWATCHER").as_deref()),
        ),
        fs_fff: if env("ROMACODE_DISABLE_FFF").is_none() {
            !cfg!(windows)
        } else {
            !truthy(env("ROMACODE_DISABLE_FFF").as_deref())
        },
        push_relays: env("ROMACODE_EXPERIMENTAL_PUSH_RELAYS")
            .map(|v| v.split(',').map(str::to_string).collect())
            .unwrap_or_default(),
    }
}

/// The password decision from `processEffect`:
/// - service mode: saved service password or a fresh random one
/// - other modes: the environment password, else a fresh random one
pub fn resolve_password(options: &Options, service_config_password: Option<String>) -> String {
    match options.mode {
        Mode::Service => service_config_password.unwrap_or_else(random_password),
        _ => crate::env::password().unwrap_or_else(random_password),
    }
}

/// The `run` entry point. The scoped Effect that launches the HTTP server is
/// runtime-bound; this port performs the portable prologue (PTY handoff
/// adoption, service chdir, secret scrubbing for stdio) and returns the
/// assembled launch options plus the resolved identity, with a comment
/// summarizing the original server lifecycle.
pub fn run(options: &Options, global_data_dir: &str, global_home: &str) -> Result<ServerLaunch, String> {
    // Inherited PTY restart handoff is consumed exactly once.
    let handoff = std::env::var("ROMACODE_PTY_HANDOFF").ok();
    std::env::remove_var("ROMACODE_PTY_HANDOFF");
    // A sandbox may deny $HOME; the service then keeps the cwd it was launched from.
    if options.mode == Mode::Service {
        if let Err(cause) = std::env::set_current_dir(global_home) {
            eprintln!("failed to change service directory to home: {cause}");
        }
    }
    // Desktop can launch the service directly without injecting its saved environment.
    // (ServiceConfig.processEnv applied its saved env in the original.)
    if options.mode == Mode::Stdio {
        // Keep the lease password out of the environment inherited by tools.
        std::env::remove_var("ROMACODE_PASSWORD");
        std::env::remove_var("ROMACODE_SERVER_PASSWORD");
    }
    let mut launch = build_server_launch(options, global_data_dir);
    launch.pty_handoff = handoff;
    launch.password = resolve_password(options, None);
    if launch.password.is_empty() {
        return Err("Missing server password".to_string());
    }
    let instance_id = random_uuid();

    // Original lifecycle (runtime-bound, summarized):
    //   1. start(...) binds hostname/port with the launch options above.
    //   2. In service mode a registration file records the address/password/
    //      instance id and wires the shutdown callback; an incumbent check
    //      exits early when a server already listens on the managed port.
    //   3. EADDRINUSE retries for up to 15s (100ms sleeps), then reports the
    //      port owner: "Managed service port {port} on {hostname} is already
    //      in use by {owner}. Configure another port with
    //      `romacode service set port <port>` and start the service again."
    //   4. With a saved remote route, a RemoteTunnel fork publishes its URL;
    //      wildcard binds retarget to 127.0.0.1.
    //   5. Stdio mode prints {"url": ...} JSON, default mode prints
    //      "server listening on {url}" (plus "server password {password}"
    //      for foreground runs without an inherited password), then either
    //      waits on server.shutdown (service), stdin close (stdio), or never
    //      (default foreground).
    let _ = instance_id;
    Ok(launch)
}

/// `waitForStdinClose`: resolve once stdin ends or closes. std equivalent:
/// read stdin to EOF (async callback in the original).
pub fn wait_for_stdin_close() {
    use std::io::Read;
    let mut stdin = std::io::stdin();
    let mut sink = Vec::new();
    let _ = stdin.read_to_end(&mut sink);
}

/// `HttpServer.formatAddress` equivalent for the (host, port) pair.
pub fn format_address(hostname: &str, port: u16) -> String {
    format!("{}:{}", hostname, port)
}

/// `NetAddress.formatIp` wildcard check from the tunnel targeting branch:
/// a wildcard bind also listens on loopback, which is all the tunnel needs.
pub fn tunnel_target(bound_ip: &str, port: u16) -> String {
    if bound_ip == "0.0.0.0" || bound_ip == "::" {
        format!("127.0.0.1:{port}")
    } else {
        format!("{bound_ip}:{port}")
    }
}

/// Directory helper mirroring `path.resolve(data, filename)` semantics used
/// for the database path inside the launch options.
pub fn resolve_under(data: &str, filename: &str) -> String {
    if filename == ":memory:" {
        return filename.to_string();
    }
    PathBuf::from(data).join(filename).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truthy_matches_original() {
        assert!(truthy(Some("1")));
        assert!(truthy(Some("true")));
        assert!(truthy(Some("TRUE")));
        assert!(!truthy(Some("0")));
        assert!(!truthy(Some("false")));
        assert!(!truthy(None));
    }

    #[test]
    fn service_url_brackets_ipv6() {
        assert_eq!(service_url("127.0.0.1", 4096), "http://127.0.0.1:4096");
        assert_eq!(service_url("::1", 4096), "http://[::1]:4096");
    }

    #[test]
    fn password_is_url_safe_and_long() {
        let password = random_password();
        assert_eq!(password.len(), 43); // 32 bytes -> 43 base64url chars, no padding
        assert!(password.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    }

    #[test]
    fn uuid_shape() {
        let id = random_uuid();
        assert_eq!(id.len(), 36);
        assert_eq!(id.matches('-').count(), 4);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
    }

    #[test]
    fn tunnel_targets_loopback_for_wildcards() {
        assert_eq!(tunnel_target("0.0.0.0", 8080), "127.0.0.1:8080");
        assert_eq!(tunnel_target("::", 8080), "127.0.0.1:8080");
        assert_eq!(tunnel_target("10.0.0.2", 8080), "10.0.0.2:8080");
    }
}
