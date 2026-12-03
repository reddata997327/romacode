//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/machine/common.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import {
//!     isConflictError, isForbiddenError, isInvalidRequestError,
//!     isMachineNotFoundError, isServiceUnavailableError, Romacode,
//!     type MachineInfo, type MachineInvite, type MachineStatus, type MachineUpdateResult,
//!   } from "@romacode/client/promise"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { MACHINE_LINK_PATH } from "@romacode/protocol/groups/machine"
//!   import type { Machine } from "@romacode/schema/machine"
//!   import { Effect, Option } from "effect"
//!   import { EOL } from "node:os"
//!   import { Server, Standalone } from "../../commands"
//!   import { ServerConnection } from "../../../services/server-connection"
//!   import { ServiceConfig } from "../../../services/service-config"
//!   import { isLoopback } from "../../../services/service-urls"
//!   import { errorMessage } from "../../../util/error"
//!
//! The client/service wiring is runtime-bound; the reach ordering, all
//! formatting functions, error classification and expiry rendering are
//! implemented in full.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `MACHINE_LINK_PATH` from the protocol package.
pub const MACHINE_LINK_PATH: &str = "/machine/link";

/// `isLoopback(hostname)` from services/service-urls.
pub fn is_loopback(hostname: &str) -> bool {
    let normalized = hostname.trim_end_matches('.');
    if normalized == "localhost" || normalized.ends_with(".localhost") || normalized == "::1" || normalized == "[::1]" {
        return true;
    }
    is_ipv4(normalized) && normalized.starts_with("127.")
}

fn is_ipv4(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) && p.parse::<u16>().map(|n| n <= 255).unwrap_or(false))
}

/// `Machine.Reach` entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    Url { url: String },
    Iroh,
}

/// `machineReach(urls)`: build `{link path}` URLs, ws/wss swap, non-loopback
/// first, deduplicated.
pub fn machine_reach(urls: &[String]) -> Vec<Reach> {
    let parsed: Vec<(String, bool)> = urls
        .iter()
        .map(|raw| {
            let base = raw.trim_end_matches('/');
            let joined = format!("{base}{MACHINE_LINK_PATH}");
            let (href, loopback) = if let Some(rest) = joined.strip_prefix("https://") {
                (format!("wss://{rest}"), is_loopback(host_of(rest)))
            } else {
                let rest = joined.strip_prefix("http://").unwrap_or(&joined[..]);
                (format!("ws://{rest}"), is_loopback(host_of(rest)))
            };
            (href, loopback)
        })
        .collect();
    let mut ordered: Vec<&(String, bool)> = parsed.iter().filter(|(_, loopback)| !loopback).collect();
    ordered.extend(parsed.iter().filter(|(_, loopback)| *loopback));
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for (href, _) in ordered {
        if !seen.contains(href) {
            seen.push(href.clone());
            out.push(Reach::Url { url: href.clone() });
        }
    }
    out
}

fn host_of(authority: &str) -> &str {
    let authority = authority.split('/').next().unwrap_or(authority);
    // strip port, minding IPv6 brackets
    if let Some(start) = authority.rfind(']') {
        return &authority[..=start];
    }
    authority.split(':').next().unwrap_or(authority)
}

/// `MachineStatus`.
#[derive(Debug, Clone)]
pub enum MachineStatus {
    Online {
        os: String,
        arch: String,
        version: Option<String>,
        connection: Option<ConnectionInfo>,
    },
    Offline,
    Incompatible {
        worker: String,
        server: String,
        protocol_error: bool,
    },
}

#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub kind: String,
    /// iroh route path, when present.
    pub route_path: Option<String>,
    /// Round-trip time in milliseconds.
    pub rtt: Option<f64>,
}

/// `MachineInfo` row for the list renderer.
#[derive(Debug, Clone)]
pub struct MachineInfo {
    pub id: String,
    pub status: MachineStatus,
}

/// `formatMachineDetails(status)`.
pub fn format_machine_details(status: &MachineStatus) -> Option<String> {
    match status {
        MachineStatus::Online { os, arch, version, connection } => {
            let carrier = connection.as_ref().map(|connection| {
                let mut parts = vec![connection.kind.clone()];
                if let Some(path) = &connection.route_path {
                    parts.push(path.clone());
                }
                if let Some(rtt) = connection.rtt {
                    parts.push(format!("{}ms", rtt.round() as i64));
                }
                parts.join(" ")
            });
            let mut segments = vec![format!("{os}/{arch}")];
            if let Some(version) = version {
                segments.push(format!("v{version}"));
            }
            if let Some(carrier) = carrier {
                if !carrier.is_empty() {
                    segments.push(carrier);
                }
            }
            Some(segments.join("  "))
        }
        MachineStatus::Incompatible { worker, server, protocol_error } => {
            if *protocol_error {
                return Some("worker sent a first message this server can't read; update romacode-worker on that machine".to_string());
            }
            let update = if worker.as_str() < server.as_str() {
                "update romacode-worker on that machine"
            } else {
                "update Romacode on this server"
            };
            Some(format!("worker speaks protocol {worker}, this server needs {server}; {update}"))
        }
        MachineStatus::Offline => None,
    }
}

/// `formatMachineList(machines)`.
pub fn format_machine_list(machines: &[MachineInfo]) -> String {
    if machines.is_empty() {
        return "No machines added.".to_string();
    }
    let name_width = machines.iter().map(|m| m.id.chars().count()).max().unwrap_or(0);
    let status_width = machines
        .iter()
        .map(|m| status_type(&m.status).chars().count())
        .max()
        .unwrap_or(0);
    machines
        .iter()
        .map(|machine| {
            match format_machine_details(&machine.status) {
                None => format!("{:<width$}  {}", machine.id, status_type(&machine.status), width = name_width),
                Some(details) => format!(
                    "{:<w1$}  {:<w2$}  {}",
                    machine.id,
                    status_type(&machine.status),
                    details,
                    w1 = name_width,
                    w2 = status_width
                ),
            }
        })
        .collect::<Vec<_>>()
        .join(eol())
}

fn status_type(status: &MachineStatus) -> &'static str {
    match status {
        MachineStatus::Online { .. } => "online",
        MachineStatus::Offline => "offline",
        MachineStatus::Incompatible { .. } => "incompatible",
    }
}

/// `MachineUpdateResult`.
#[derive(Debug, Clone)]
pub struct MachineUpdateResult {
    pub machine: String,
    pub state: &'static str,
    pub version: String,
    pub running_processes: Option<i64>,
    pub active_forwards: Option<i64>,
}

/// `formatMachineUpdate(result)`.
pub fn format_machine_update(result: &MachineUpdateResult) -> String {
    match result.state {
        "up-to-date" => format!("{} already runs worker {}.", result.machine, result.version),
        "downloading" => format!("{} is downloading worker {}.", result.machine, result.version),
        "draining" => format!(
            "{} has worker {} ready and restarts once {} and {} finish.",
            result.machine,
            result.version,
            plural(result.running_processes.unwrap_or(0), "running command"),
            plural(result.active_forwards.unwrap_or(0), "port forward")
        ),
        "restarting" => format!("{} is restarting on worker {}.", result.machine, result.version),
        other => format!("{}: {other}", result.machine),
    }
}

/// Classified server errors, standing in for the `is*Error` guards.
#[derive(Debug, Clone)]
pub enum MachineError {
    Forbidden,
    InvalidName,
    InvalidVersion { message: String },
    MachineNotFound { machine: String },
    Conflict { resource: Option<String>, message: String },
    ServiceUnavailable { message: String },
    Other(String),
}

/// `formatMachineError(error, name)`.
pub fn format_machine_error(error: &MachineError, name: Option<&str>) -> String {
    match error {
        MachineError::Forbidden => "Machines are experimental and disabled on this server. Turn them on with ROMACODE_FLAGS=machines or experimental.machines: true in your config.".to_string(),
        MachineError::InvalidName => {
            let label = match name {
                None => "That name".to_string(),
                Some(name) => json_quote(name),
            };
            format!("{label} is not a valid machine name. Use lowercase letters, digits, and hyphens, starting with a letter, 2 to 63 characters, and not \"local\".")
        }
        MachineError::MachineNotFound { machine } => {
            format!("No machine named {}.", json_quote(name.unwrap_or(machine)))
        }
        MachineError::Conflict { resource, .. } => {
            let target = name.or(resource.as_deref());
            let label = match target {
                None => "This machine".to_string(),
                Some(target) => format!("Machine {}", json_quote(target)),
            };
            format!("{label} is already paired. Pass --replace to issue a new join string; once the new computer joins, the computer currently paired stops being able to connect.")
        }
        MachineError::InvalidVersion { message } | MachineError::ServiceUnavailable { message } => message.clone(),
        MachineError::Other(message) => message.clone(),
    }
}

fn json_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `plural(count, noun)`.
pub fn plural(count: i64, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

/// `formatExpiry(expires, now)`.
pub fn format_expiry(expires: i64, now: i64) -> String {
    let remaining = (expires - now).max(0);
    let minutes = (remaining / 60_000.0).round() as i64;
    let at = clock_time(expires);
    if minutes == 0 {
        return format!("Expires in less than a minute (at {at}).");
    }
    format!("Expires in {} {} (at {at}).", minutes, if minutes == 1 { "minute" } else { "minutes" })
}

/// Two-digit `HH:MM` local time; std has no locale clock, so UTC stands in.
fn clock_time(ms: i64) -> String {
    let secs = ms.div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}", secs / 3600, (secs % 3600) / 60)
}

/// Inputs to `formatMachineAdd`.
pub struct MachineAddView {
    pub name: String,
    pub join: String,
    pub expires: i64,
    pub reach: Vec<Reach>,
    pub tty: bool,
    pub now: Option<i64>,
}

/// `formatMachineAdd(input)`.
pub fn format_machine_add(input: &MachineAddView) -> String {
    if !input.tty {
        return format!("{}{}", input.join, eol());
    }
    let addresses: Vec<String> = if input.reach.is_empty() {
        vec!["  (none)".to_string()]
    } else {
        input
            .reach
            .iter()
            .map(|entry| match entry {
                Reach::Iroh => "  iroh".to_string(),
                Reach::Url { url } => format!("  {url}"),
            })
            .collect()
    };
    let access = if input.reach.iter().any(|entry| matches!(entry, Reach::Iroh)) {
        "Works from any network."
    } else if input.reach.iter().any(|entry| {
        matches!(entry, Reach::Url { url } if !is_loopback(host_of(url.split("://").nth(1).unwrap_or(url))))
    }) {
        "Works from computers that can reach one of these addresses."
    } else {
        "Only works on this computer. Pass --url with an address other computers can reach."
    };
    format!(
        "{}{}",
        [
            format!("Machine: {}", input.name),
            format_expiry(
                input.expires,
                input.now.unwrap_or_else(|| {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as i64
                })
            ),
            String::new(),
            input.join.clone(),
            String::new(),
            access.to_string(),
            "Addresses:".to_string(),
        ]
        .into_iter()
        .chain(addresses)
        .collect::<Vec<_>>()
        .join(eol()),
        eol()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_detection() {
        assert!(is_loopback("localhost"));
        assert!(is_loopback("app.localhost"));
        assert!(is_loopback("127.0.0.1"));
        assert!(is_loopback("::1"));
        assert!(is_loopback("[::1]"));
        assert!(is_loopback("example.com."));
        assert!(!is_loopback("example.com"));
        assert!(!is_loopback("10.0.0.1"));
    }

    #[test]
    fn reach_orders_remote_first_and_swaps_scheme() {
        let urls = vec!["http://127.0.0.1:4096".to_string(), "https://tunnel.example.com".to_string()];
        let reach = machine_reach(&urls);
        match &reach[0] {
            Reach::Url { url } => assert_eq!(url, "wss://tunnel.example.com/machine/link"),
            other => panic!("expected url, got {other:?}"),
        }
        match &reach[1] {
            Reach::Url { url } => assert_eq!(url, "ws://127.0.0.1:4096/machine/link"),
            other => panic!("expected url, got {other:?}"),
        }
    }

    #[test]
    fn list_renders_alignment_and_details() {
        let machines = vec![
            MachineInfo {
                id: "mac".into(),
                status: MachineStatus::Online {
                    os: "darwin".into(),
                    arch: "arm64".into(),
                    version: Some("0.2.0".into()),
                    connection: Some(ConnectionInfo { kind: "ws".into(), route_path: Some("/tunnel".into()), rtt: Some(41.6) }),
                },
            },
            MachineInfo { id: "longer-name".into(), status: MachineStatus::Offline },
        ];
        let out = format_machine_list(&machines);
        let lines: Vec<&str> = out.split('\n').collect();
        // name column = 11 ("longer-name"), status column = 7 ("offline")
        assert!(lines[0].starts_with("mac          online   darwin/arm64"));
        assert!(lines[0].contains("v0.2.0"));
        assert!(lines[0].contains("42ms"));
        assert!(lines[1].starts_with("longer-name  offline"));
    }

    #[test]
    fn incompatible_details() {
        let out = format_machine_details(&MachineStatus::Incompatible {
            worker: "1".into(),
            server: "2".into(),
            protocol_error: false,
        })
        .unwrap();
        assert_eq!(out, "worker speaks protocol 1, this server needs 2; update romacode-worker on that machine");
    }

    #[test]
    fn update_result_messages() {
        let result = MachineUpdateResult {
            machine: "m1".into(),
            state: "draining",
            version: "0.3.0".into(),
            running_processes: Some(1),
            active_forwards: Some(0),
        };
        let out = format_machine_update(&result);
        assert!(out.contains("has worker 0.3.0 ready"));
        assert!(out.contains("1 running command"));
        assert!(out.contains("0 port forwards"));
    }

    #[test]
    fn expiry_rendering() {
        let now = 1_700_000_000_000;
        assert!(format_expiry(now + 30_000, now).starts_with("Expires in less than a minute"));
        assert!(format_expiry(now + 120_000, now).starts_with("Expires in 2 minutes"));
        assert!(format_expiry(now + 60_000, now).starts_with("Expires in 1 minute"));
    }
}
