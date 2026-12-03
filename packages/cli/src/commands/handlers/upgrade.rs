//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/upgrade.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { intro, log, outro, spinner } from "@clack/prompts"
//!   import { Effect, Option } from "effect"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { Updater } from "../../services/updater"
//!   import { handlePromptErrors } from "../../ui/prompt"
//!   import { ROMACODE_VERSION } from "../../version"
//!   import { stripVTControlCharacters } from "node:util"
//!
//! The clack prompt UI (intro/outro/spinner) is terminal-runtime-bound and
//! rendered here as plain log lines; the error formatting machinery
//! (wrap/field/formatUpgradeError) is implemented exactly. Async Effect in
//! the original.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::services::updater::UpgradeError;

/// Parsed upgrade input.
#[derive(Debug, Clone, Default)]
pub struct UpgradeInput {
    /// Version to upgrade to (`--target`, optional positional).
    pub target: Option<String>,
    /// Installation method (`--method/-m`), one of `Updater.methods`.
    pub method: Option<String>,
}

/// `stripVTControlCharacters` + `\r` removal + trim.
pub fn clean(value: &str) -> String {
    crate::services::updater::strip_vt(value).replace('\r', "").trim().to_string()
}

/// `line(value)`: cleaned value with whitespace runs collapsed.
pub fn collapse_line(value: &str) -> String {
    let mut out = String::new();
    for c in clean(value).chars() {
        if c.is_whitespace() {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    out.trim_end().to_string()
}

/// `wrap(value, width)`: greedy word wrap over `\n`-split sources; sources
/// that already fit pass through unchanged.
pub fn wrap(value: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for source in value.split('\n') {
        if source.chars().count() <= width {
            out.push(source.to_string());
            continue;
        }
        let mut current = String::new();
        for word in source.split_whitespace() {
            if !current.is_empty() && current.chars().count() + word.chars().count() + 1 > width {
                out.push(std::mem::take(&mut current));
                current = word.to_string();
            } else if current.is_empty() {
                current = word.to_string();
            } else {
                current.push(' ');
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    out
}

/// `field(label, value)`: 9-character label column, wrapped continuation lines.
pub fn field(label: &str, value: &str, columns: usize) -> String {
    let prefix = format!("{:<9}", label);
    let width = (columns.saturating_sub(prefix.len() + 10)).clamp(24, 61).max(24);
    let lines = wrap(value, width);
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                format!("{prefix}{line}")
            } else {
                format!("{}{line}", " ".repeat(prefix.len()))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `formatUpgradeError(error)`.
pub fn format_upgrade_error(error: &UpgradeError, columns: usize) -> String {
    let detail_width = columns.saturating_sub(7).max(24);
    let detail = wrap(&clean(&error.detail), detail_width).join("\n");
    let mut lines = vec![collapse_line(&error.title), String::new(), detail];
    if let Some(command) = &error.command {
        lines.push(String::new());
        lines.push(field("Command", &collapse_line(command), columns));
    }
    lines.push(field("Retry", &collapse_line(&error.retry), columns));
    lines.join("\n")
}

/// The handler. The updater service calls are callback-injected; the clack
/// chrome is emitted as plain lines with the same wording. Returns the
/// process exit code (the original failed with a formatted UpgradeError).
pub fn run(
    input: &UpgradeInput,
    stdout_columns: usize,
    detect_method: impl FnOnce() -> Option<String>,
    latest_version: impl FnOnce(&str) -> Result<String, UpgradeError>,
    upgrade: impl FnOnce(&str, &str) -> Result<(), UpgradeError>,
    log_line: &mut impl FnMut(&str),
) -> i32 {
    log_line("Upgrade"); // intro("Upgrade")
    let method = input.method.clone().or_else(detect_method);
    let Some(method) = method else {
        log_line("Could not detect the installation method. Pass --method to choose how to upgrade Romacode.");
        return 1;
    };
    log_line(&format!("Using method: {method}"));
    let target = match input.target.clone().map(Ok).unwrap_or_else(|| latest_version(&method)) {
        Ok(target) => target,
        Err(error) => {
            log_line(&format_upgrade_error(&error, stdout_columns));
            return 1;
        }
    };
    let version = target.trim().strip_prefix('v').unwrap_or(target.trim()).to_string();
    if version == crate::version::ROMACODE_VERSION {
        log_line(&format!("Romacode upgrade skipped: {version} is already installed"));
        log_line("Done"); // outro("Done")
        return 0;
    }
    log_line(&format!("From {} \u{2192} {}", crate::version::ROMACODE_VERSION, version));
    log_line("Upgrading..."); // spinner().start("Upgrading...")
    match upgrade(&method, &target) {
        Ok(()) => {
            log_line("Upgrade complete"); // progress.stop("Upgrade complete")
            log_line("Done");
            0
        }
        Err(error) => {
            log_line("Upgrade failed"); // progress.stop("Upgrade failed", 1)
            log_line(&format_upgrade_error(&error, stdout_columns));
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_respects_width_and_keeps_short_lines() {
        assert_eq!(wrap("short", 10), vec!["short"]);
        let wrapped = wrap("aaaa bbbb cccc dddd", 9);
        assert_eq!(wrapped, vec!["aaaa", "bbbb cccc", "dddd"]);
        assert_eq!(wrap("a\nb", 1), vec!["a", "b"]);
    }

    #[test]
    fn field_indents_continuations() {
        let out = field("Retry", "run the command again", 80);
        assert!(out.starts_with("Retry    ")); // 5 + padEnd(9) => 9-char label column
        assert_eq!(out.lines().count(), 1);
    }

    #[test]
    fn upgrade_error_formatting() {
        let error = UpgradeError::new(
            "The Romacode installer failed",
            "curl exited with code 1",
            Some("romacode upgrade 1.2.3 --method curl"),
            "Fix the issue above, then run romacode upgrade again.",
        );
        let out = format_upgrade_error(&error, 80);
        assert!(out.starts_with("The Romacode installer failed\n\ncurl exited with code 1"));
        assert!(out.contains("Command  romacode upgrade 1.2.3 --method curl"));
        assert!(out.contains("Retry    Fix the issue above"));
    }

    #[test]
    fn run_reports_missing_method_and_up_to_date() {
        let mut log: Vec<String> = Vec::new();
        let mut sink = |line: &str| log.push(line.to_string());
        let status = run(
            &UpgradeInput::default(),
            80,
            || None,
            |_| Ok("1.0.0".into()),
            |_, _| Ok(()),
            &mut sink,
        );
        assert_eq!(status, 1);
        let mut log: Vec<String> = Vec::new();
        let mut sink = |line: &str| log.push(line.to_string());
        let status = run(
            &UpgradeInput { target: Some(crate::version::ROMACODE_VERSION.to_string()), method: Some("npm".into()) },
            80,
            || Some("npm".into()),
            |_| Ok("1.0.0".into()),
            |_, _| Ok(()),
            &mut sink,
        );
        assert_eq!(status, 0);
        assert!(log.iter().any(|line| line.contains("already installed")));
    }
}
