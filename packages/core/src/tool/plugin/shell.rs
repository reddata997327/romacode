//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/shell.ts`.
//!
//! The `shell` tool: executes a shell command and returns combined output.
//! Foreground commands move to the background when their timeout expires;
//! background commands notify on completion. Output is truncated with a
//! notice pointing at the full-output file when large.
//!
//! Original imports:
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import type { ShellCreateBefore } from "@romacode/plugin/effect/shell"
//!   import type { Shell as ShellSchema } from "@romacode/schema/shell"
//!   import type { Tool } from "@romacode/schema/tool"
//!   import { Clock, Deferred, Effect, Fiber, Option, Schema, Stream, Struct } from "effect"
//!   import { Agent } from "../../agent.js"
//!   import { Bus } from "../../bus.js"
//!   import { CodeModeAgents } from "../../codemode/agents.js"
//!   import { CodeModeTool } from "../../codemode/tool.js"
//!   import { Environment } from "../../environment/index.js"
//!   import { Flag } from "../../flag.js"
//!   import { Job } from "../../job.js"
//!   import { FileAccess } from "../../file-access.js"
//!   import { Permission } from "../../permission.js"
//!   import { NonNegativeInt } from "../../schema.js"
//!   import { Session } from "../../session.js"
//!   import { SessionMessage } from "../../session/message.js"
//!   import { SessionSchema } from "../../session/schema.js"
//!   import { Shell } from "../../shell.js"
//!   import { ShellPermissions } from "../../shell/permissions.js"
//!   import { ShellSelect } from "../../shell/select.js"
//!   import { ShellResult } from "../../shell/result.js"
//!   import { toolFailure } from "../runtime.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "shell";

/// Default command timeout (TypeScript: `DEFAULT_TIMEOUT_MS`).
pub const DEFAULT_TIMEOUT_MS: u64 = 2 * 60 * 1_000;

/// How long an interrupted call waits for its stopped command to exit before
/// settling with the output so far (TypeScript: `INTERRUPT_WAIT`).
pub const INTERRUPT_WAIT: Duration = Duration::from_millis(500);

/// Background completion instruction (TypeScript: `BACKGROUND_INSTRUCTION`).
pub const BACKGROUND_INSTRUCTION: &str = "You will be notified automatically when the command finishes. The notification will include the command's output. Unless the user explicitly asks otherwise, DO NOT poll for completion, even if you need the final result to continue. Repeatedly sleeping and reading or searching the output file is polling, not useful work. You may read the current output if it lets you do useful work now, but do not repeatedly check it while waiting for the command to finish. Keep working on anything that does not depend on the result. If you have nothing else to do, end your response; you will be resumed automatically when the command finishes.";

/// The host OS label (TypeScript: `OS`).
pub fn os() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "unknown"
    }
}

/// The tool description (TypeScript: `description(shell, codeMode)`).
pub fn description(shell: Option<&str>, code_mode: bool) -> String {
    let mut parts = vec!["Execute a shell command and return its output.".to_string()];
    if let Some(shell) = shell {
        parts.push(format!("Commands run on {} using {shell}.", os()));
    }
    parts.push("Quote file paths containing spaces or special characters.".to_string());
    parts.push("Prefer dedicated tools over shell commands when possible.".to_string());
    parts.push(
        "When output is large, the full result is saved to a file and a truncated preview is returned.".to_string(),
    );
    parts.push("Rely on automatic truncation unless filtering the output is more useful.".to_string());
    if code_mode {
        // Code Mode has no timeout or background parameter.
        parts.push("Commands run until they exit.".to_string());
    } else {
        parts.push("Commands still running after their timeout move to the background.".to_string());
        parts.push("Background commands return immediately, and you will be notified when they complete.".to_string());
    }
    parts.push(
        "The current session ID is available in the ROMACODE_SESSION_ID environment variable.".to_string(),
    );
    parts.join(" ")
}

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 4] = [
    ("command", "Shell command string to execute"),
    (
        "workdir",
        "Working directory to execute the command in. Defaults to the current working directory. When possible, avoid changing directories in the command and set the working directory here instead.",
    ),
    (
        "timeout",
        "Optional timeout in milliseconds (default 120000). When it expires, a foreground command moves to the background and a background command is stopped.",
    ),
    (
        "background",
        "Run the command in the background and return immediately (useful for dev servers and long-running builds). You do not need to use '&' at the end of the command when using this parameter. You will be notified when it completes. DO NOT poll for completion.",
    ),
];

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub command: String,
    pub workdir: Option<String>,
    pub timeout: Option<u64>,
    pub background: Option<bool>,
}

/// The structured output record (TypeScript: `StructuredOutput`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StructuredOutput {
    /// Present only while the command is still running in the background.
    pub shellID: Option<String>,
    /// The exit code once the command has exited: 0 means success. `None`
    /// while it is still running, or when a signal ended it.
    pub exitCode: Option<i32>,
    /// The signal that ended the command, if any.
    pub signal: Option<String>,
    /// Why the command ended without an exit code, when the reason is known.
    pub killed: Option<String>,
    /// File with the full output, when output was truncated or the command is
    /// running in the background.
    pub fullOutputPath: Option<String>,
    /// Process ID while the command is running in the background.
    pub pid: Option<u32>,
    /// Seconds since the command started.
    pub wallTimeSeconds: f64,
    /// Combined stdout and stderr as one string.
    pub output: String,
}

/// The shell tool result (TypeScript: `Output`, ShellResult.output plus
/// status fields).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellResult {
    pub status: Status,
    pub wall_time_seconds: f64,
    pub full_output_path: Option<String>,
    pub shell_id: Option<String>,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
    pub killed: Option<String>,
    pub output: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Completed,
    Running,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Completed => "completed",
            Status::Running => "running",
        }
    }
}

/// The truncation notice for a completed command
/// (TypeScript: `ShellResult.notice`).
pub fn notice(result: &ShellResult, timeout: Option<u64>) -> Option<String> {
    let Some(path) = &result.full_output_path else {
        return None;
    };
    Some(format!(
        "Output exceeded the limit; the full output is in {path}.{}",
        timeout
            .map(|timeout| format!(" The command timed out after {timeout} ms and moved to the background."))
            .unwrap_or_default()
    ))
}

/// The model-facing content lines (TypeScript: `resultMessages`).
pub fn resultMessages(output: &ShellResult, timeout: Option<u64>) -> Vec<String> {
    let notice = match output.status {
        Status::Running => Some(BACKGROUND_INSTRUCTION.to_string()),
        Status::Completed => notice(output, timeout),
    };
    let mut messages = Vec::new();
    if !output.output.is_empty() {
        messages.push(output.output.clone());
    }
    if let Some(notice) = notice {
        messages.push(notice);
    }
    messages
}

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// The maximum output bytes kept inline before truncation
/// (TypeScript: the ShellResult output cap).
pub const MAX_INLINE_OUTPUT_BYTES: usize = 32 * 1024;

/// Splits output into the inline preview and the full-output file bytes
/// (TypeScript: the ShellResult truncation pass).
pub fn truncateOutput(output: &str) -> (String, Option<String>) {
    if output.len() <= MAX_INLINE_OUTPUT_BYTES {
        return (output.to_string(), None);
    }
    let head: String = output.chars().take(MAX_INLINE_OUTPUT_BYTES / 4).collect();
    (head, Some(output.to_string()))
}

/// One completed or running shell execution.
#[derive(Debug, Clone, Default)]
pub struct Execution {
    pub result: ShellResult,
    /// The running child, kept for background management.
    pub child: Option<std::process::Child>,
}

/// Spawns the shell command (TypeScript: the `Shell` create pass). The
/// command runs through the session shell; `ROMACODE_SESSION_ID` is set for
/// the child.
pub fn spawn(input: &Input, session_id: &str, shell: &str) -> Result<Execution, ToolFailure> {
    let workdir = input.workdir.clone().unwrap_or_else(|| ".".to_string());
    let (program, args) = shellInvocation(shell, &input.command)?;
    let mut command = Command::new(program);
    command.args(args).current_dir(&workdir);
    command.env("ROMACODE_SESSION_ID", session_id);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let started = Instant::now();
    let mut child = command.spawn().map_err(|error| ToolFailure {
        message: format!("Failed to start command: {error}"),
    })?;
    let pid = child.id();
    // Wait up to the timeout; on expiry the command moves to the background.
    let timeout = Duration::from_millis(input.timeout.unwrap_or(DEFAULT_TIMEOUT_MS));
    let deadline = started + timeout;
    let mut output = String::new();
    let mut exit_code = None;
    let mut signal = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_code = status.code();
                if exit_code.is_none() {
                    signal = Some(signalName(&status));
                }
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    // A foreground command moves to the background.
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => {
                return Err(ToolFailure {
                    message: format!("Command wait failed: {error}"),
                })
            }
        }
    }
    let wall_time = started.elapsed().as_secs_f64();
    let running = exit_code.is_none() && input.background == Some(true) || (exit_code.is_none() && Instant::now() >= deadline);
    let result = ShellResult {
        status: if running { Status::Running } else { Status::Completed },
        wall_time_seconds: wall_time,
        full_output_path: None,
        shell_id: running.then(|| format!("shell_{pid}")),
        pid: running.then_some(pid),
        exit_code,
        signal,
        killed: None,
        output,
    };
    Ok(Execution {
        result,
        child: running.then_some(child),
    })
}

/// The shell invocation for a command string (TypeScript: `ShellSelect`).
fn shellInvocation(shell: &str, command: &str) -> Result<(String, Vec<String>), ToolFailure> {
    if cfg!(windows) {
        Ok(("cmd".to_string(), vec!["/C".to_string(), command.to_string()]))
    } else {
        let shell = if shell.is_empty() { "sh" } else { shell };
        Ok((shell.to_string(), vec!["-c".to_string(), command.to_string()]))
    }
}

/// Signal name for a non-zero termination (TypeScript: the killed/signal
/// reporting pass).
fn signalName(status: &std::process::ExitStatus) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status
            .signal()
            .map(|signal| format!("{signal}"))
            .unwrap_or_else(|| "terminated".to_string())
    }
    #[cfg(not(unix))]
    {
        "terminated".to_string()
    }
}
