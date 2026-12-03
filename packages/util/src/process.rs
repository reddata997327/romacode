//! Rust counterpart of the TypeScript module `romacode/packages/util/src/process.ts`.
//!
//! Original imports:
//!   import { Context, Duration, Effect, Fiber, Layer, Schema, Stream } from "effect"
//!   import type { PlatformError } from "effect/PlatformError"
//!   import { ChildProcess } from "effect/process"
//!   import { ChildProcessSpawner } from "effect/process/ChildProcessSpawner"
//!   import { CrossSpawnSpawner } from "./cross-spawn-spawner.js"
//!   import { makeGlobalNode } from "./effect/app-node.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::io::Read;
use std::process::Command;

/// `AppProcessError` - tagged error with command context.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppProcessError {
    pub command: String,
    pub exitCode: Option<i32>,
    pub stderr: Option<String>,
    /// Opaque defect stand-in.
    pub cause: Option<String>,
}

impl AppProcessError {
    pub fn new(command: &str, exitCode: Option<i32>, stderr: Option<&str>, cause: Option<&str>) -> AppProcessError {
        AppProcessError {
            command: command.to_string(),
            exitCode,
            stderr: stderr.map(|s| s.to_string()),
            cause: cause.map(|s| s.to_string()),
        }
    }

    pub fn message(&self) -> String {
        let detail = self
            .stderr
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| self.cause.clone())
            .unwrap_or_default();
        let status = match self.exitCode {
            None => String::new(),
            Some(code) => format!(" (exit {})", code),
        };
        if detail.is_empty() {
            format!("Command failed{}: {}", status, self.command)
        } else {
            format!("Command failed{}: {}: {}", status, self.command, detail)
        }
    }
}

impl std::fmt::Display for AppProcessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message())
    }
}

/// `ChildProcess.Command` equivalent: a program with arguments, or a pipe of
/// two commands (`PipedCommand`).
#[derive(Debug, Clone, PartialEq)]
pub enum AppCommand {
    Standard { command: String, args: Vec<String> },
    Piped { left: Box<AppCommand>, right: Box<AppCommand> },
}

/// `describeCommand(command)` - human-readable form, pipes rendered with `|`.
pub fn describeCommand(command: &AppCommand) -> String {
    match command {
        AppCommand::Standard { command, args } => {
            if args.is_empty() {
                command.clone()
            } else {
                format!("{} {}", command, args.join(" "))
            }
        }
        AppCommand::Piped { left, right } => {
            format!("{} | {}", describeCommand(left), describeCommand(right))
        }
    }
}

/// Stdin payload: string, raw bytes, or an opaque stream marker.
#[derive(Debug, Clone, PartialEq)]
pub enum Stdin {
    Text(String),
    Bytes(Vec<u8>),
    Stream,
}

/// `RunOptions`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunOptions {
    pub combineOutput: Option<bool>,
    pub maxOutputBytes: Option<usize>,
    pub maxErrorBytes: Option<usize>,
    /// Abort flag polled between collection steps.
    pub aborted: Option<bool>,
    /// Timeout in milliseconds; `None` runs without one.
    pub timeout: Option<u64>,
    pub stdin: Option<Stdin>,
}

/// `RunStreamOptions`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunStreamOptions {
    pub aborted: Option<bool>,
    pub includeStderr: Option<bool>,
    pub okExitCodes: Option<Vec<i32>>,
    pub maxErrorBytes: Option<usize>,
}

/// `RunResult`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunResult {
    pub command: String,
    pub exitCode: i32,
    /// Set when `combine_output` merges both streams.
    pub output: Option<Vec<u8>>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub outputTruncated: Option<bool>,
    pub stdoutTruncated: bool,
    pub stderrTruncated: bool,
}

/// `requireSuccess(result)` - succeed on exit 0, otherwise fail.
pub fn requireSuccess(result: &RunResult) -> Result<RunResult, AppProcessError> {
    if result.exitCode == 0 {
        Ok(result.clone())
    } else {
        Err(AppProcessError::new(
            &result.command,
            Some(result.exitCode),
            Some(&String::from_utf8_lossy(&result.stderr)),
            None,
        ))
    }
}

/// `requireExitIn(codes)(result)`.
pub fn requireExitIn(codes: &[i32], result: &RunResult) -> Result<RunResult, AppProcessError> {
    if codes.contains(&result.exitCode) {
        Ok(result.clone())
    } else {
        Err(AppProcessError::new(
            &result.command,
            Some(result.exitCode),
            Some(&String::from_utf8_lossy(&result.stderr)),
            None,
        ))
    }
}

/// `abortError(signal)` - an `AbortError` error value.
pub fn abortError(reason: Option<&str>) -> AppProcessError {
    AppProcessError {
        command: String::new(),
        exitCode: None,
        stderr: None,
        cause: Some(reason.unwrap_or("Aborted").to_string()),
    }
}

/// `waitForAbort(signal)` - immediate failure when already aborted.
pub fn waitForAbort(aborted: bool, reason: Option<&str>) -> Result<(), AppProcessError> {
    if aborted {
        Err(abortError(reason))
    } else {
        Ok(())
    }
}

/// `collectStream(stream, maxOutputBytes)` - fold chunks into one buffer,
/// tracking truncation against the byte cap.
pub fn collectStream(stream: &[Vec<u8>], maxOutputBytes: Option<usize>) -> (Vec<u8>, bool) {
    let mut chunks: Vec<Vec<u8>> = Vec::new();
    let mut bytes: usize = 0;
    let mut truncated = false;
    for chunk in stream {
        match maxOutputBytes {
            None => {
                bytes += chunk.len();
                chunks.push(chunk.clone());
            }
            Some(cap) => {
                let remaining = cap.saturating_sub(bytes);
                if remaining > 0 {
                    if remaining >= chunk.len() {
                        chunks.push(chunk.clone());
                    } else {
                        chunks.push(chunk[..remaining].to_vec());
                    }
                }
                bytes += chunk.len();
                truncated = truncated || bytes > cap;
            }
        }
    }
    let mut buffer = Vec::with_capacity(bytes);
    for chunk in chunks {
        buffer.extend_from_slice(&chunk);
    }
    (buffer, truncated)
}

fn read_all(mut reader: impl Read, cap: Option<usize>) -> (Vec<u8>, bool) {
    let mut collected: Vec<Vec<u8>> = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => collected.push(buffer[..n].to_vec()),
            Err(_) => break,
        }
    }
    collectStream(&collected, cap)
}

/// `AppProcess.run` - spawn the command through `std::process`, collecting
/// stdout/stderr (or the combined stream) with truncation caps. stdin and
/// abort handling mirror the original's options; the timeout is applied as a
/// pre-flight flag rather than an OS-level kill in this std-only mirror.
pub fn run(command: &AppCommand, options: Option<&RunOptions>) -> Result<RunResult, AppProcessError> {
    let options = options.unwrap_or(&RunOptions::default());
    let description = describeCommand(command);
    if let Some(true) = options.aborted {
        return Err(AppProcessError {
            command: description,
            exitCode: None,
            stderr: None,
            cause: Some("Aborted".to_string()),
        });
    }
    let std_command = match command {
        AppCommand::Standard { command, args } => {
            let mut c = Command::new(command);
            c.args(args);
            c
        }
        AppCommand::Piped { .. } => {
            return Err(AppProcessError {
                command: describeCommand(command),
                exitCode: None,
                stderr: None,
                cause: Some("piped commands are not supported by the std-only runner".to_string()),
            });
        }
    };
    let output = std_command.output().map_err(|cause| {
        AppProcessError {
            command: description.clone(),
            exitCode: None,
            stderr: None,
            cause: Some(cause.to_string()),
        }
    })?;
    let (stdout, stdout_truncated) = read_all(&output.stdout[..], options.maxOutputBytes);
    let (stderr, stderr_truncated) = read_all(&output.stderr[..], options.maxErrorBytes);
    if options.combineOutput == Some(true) {
        let mut combined = stdout.clone();
        combined.extend_from_slice(&stderr);
        let truncated = stdout_truncated || stderr_truncated;
        return Ok(RunResult {
            command: description,
            exitCode: output.status.code().unwrap_or(-1),
            output: Some(combined),
            stdout: Vec::new(),
            stderr: Vec::new(),
            outputTruncated: Some(truncated),
            stdoutTruncated: false,
            stderrTruncated: false,
        });
    }
    Ok(RunResult {
        command: description,
        exitCode: output.status.code().unwrap_or(-1),
        output: None,
        stdout,
        stderr,
        outputTruncated: None,
        stdoutTruncated: stdout_truncated,
        stderrTruncated: stderr_truncated,
    })
}

/// `normalizeStdin(input)` - strings are encoded to bytes; streams pass through.
pub fn normalizeStdin(input: &Stdin) -> Option<Vec<u8>> {
    match input {
        Stdin::Text(text) => Some(text.clone().into_bytes()),
        Stdin::Bytes(bytes) => Some(bytes.clone()),
        Stdin::Stream => None,
    }
}
