//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/session/list.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Romacode, type SessionInfo } from "@romacode/client"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { Effect, Option, Stream } from "effect"
//!   import { EOL } from "node:os"
//!   import { Commands } from "../../commands"
//!   import { Runtime } from "../../../framework/runtime"
//!   import { ServerConnection } from "../../../services/server-connection"
//!   import { errorMessage } from "../../../util/error"
//!
//! The client fetch is runtime-bound; the table/JSON rendering, the pager
//! handoff rules (only for interactive stdout, no --max-count, table
//! format), and the error/exit-code behavior are implemented. Async Effect
//! in the original.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `SessionInfo` fields the handler renders.
#[derive(Debug, Clone, Default)]
pub struct SessionRow {
    pub id: String,
    pub title: Option<String>,
    pub project_id: String,
    pub directory: String,
    pub time_created: i64,
    pub time_updated: i64,
}

/// Parsed input.
#[derive(Debug, Clone, Default)]
pub struct ListInput {
    pub max_count: Option<i64>,
    /// `"table"` (default) or `"json"`.
    pub format: String,
}

/// `formatList`: `id`, sanitized title, and the last-update timestamp joined
/// with tabs, sessions joined with EOL.
pub fn format_list(sessions: &[SessionRow]) -> String {
    sessions
        .iter()
        .map(|session| {
            [
                session.id.clone(),
                clean_title(session.title.as_deref().unwrap_or("Untitled session")),
                local_timestamp(session.time_updated),
            ]
            .join("\t")
        })
        .collect::<Vec<_>>()
        .join(eol())
}

/// `.replace(/[\r\n\t]/g, " ")`
pub fn clean_title(title: &str) -> String {
    title.chars().map(|c| if c == '\r' || c == '\n' || c == '\t' { ' ' } else { c }).collect()
}

/// `new Date(ms).toLocaleString()` — locale-neutral UTC rendering stands in
/// for the host locale format.
pub fn local_timestamp(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        year,
        month,
        day,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// JSON.stringify of the mapped records (`id`, `title`, `updated`,
/// `created`, `projectId`, `directory`), two-space indent.
pub fn format_json(sessions: &[SessionRow]) -> String {
    if sessions.is_empty() {
        return "[]".to_string();
    }
    let mut out = String::from("[\n");
    for (index, session) in sessions.iter().enumerate() {
        let comma = if index + 1 < sessions.len() { "," } else { "" };
        out.push_str(&format!(
            "  {{\n    \"id\": {},\n    \"title\": {},\n    \"updated\": {},\n    \"created\": {},\n    \"projectId\": {},\n    \"directory\": {}\n  }}{}\n",
            json_string(&session.id),
            json_string(session.title.as_deref().unwrap_or("")),
            session.time_updated,
            session.time_created,
            json_string(&session.project_id),
            json_string(&session.directory),
            comma
        ));
    }
    out.push(']');
    out
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Whether the output goes through a pager: interactive stdout, no
/// `--max-count`, and table format.
pub fn use_pager(input: &ListInput, stdout_is_tty: bool) -> bool {
    stdout_is_tty && input.max_count.is_none() && input.format != "json"
}

/// Pager invocation per platform: `less -R -S`, or `cmd /c more` on Windows.
pub fn pager_command() -> (&'static str, Vec<&'static str>) {
    if cfg!(windows) {
        ("cmd", vec!["/c", "more"])
    } else {
        ("less", vec!["-R", "-S"])
    }
}

/// The handler. `fetch_page` stands in for the client calls; `pager` runs
/// the formatted output through the platform pager (returns true when the
/// pager consumed the output). Errors go to stderr with exit code 1.
pub fn run(
    input: &ListInput,
    stdout_is_tty: bool,
    fetch_page: impl FnOnce() -> Result<Vec<SessionRow>, String>,
    pager: impl FnOnce(&str) -> bool,
) -> i32 {
    match fetch_page() {
        Ok(sessions) => {
            if input.format == "table" && sessions.is_empty() {
                return 0;
            }
            let output = if input.format == "json" { format_json(&sessions) } else { format_list(&sessions) };
            let full = format!("{output}{}", eol());
            if use_pager(input, stdout_is_tty) && pager(&full) {
                return 0;
            }
            print!("{full}");
            0
        }
        Err(error) => {
            eprint!("{}{}", error, eol());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, title: &str) -> SessionRow {
        SessionRow {
            id: id.to_string(),
            title: Some(title.to_string()),
            project_id: "p".into(),
            directory: "/w".into(),
            time_created: 1_700_000_000_000,
            time_updated: 1_700_000_100_000,
        }
    }

    #[test]
    fn table_format_sanitizes_titles() {
        let out = format_list(&[row("s-1", "line1\nline2\tword"), row("s-2", "")]);
        let lines: Vec<&str> = out.split('\n').collect();
        assert_eq!(lines[0], "s-1\tline1 line2 word\t2023-11-14 22:15:00");
        assert!(lines[1].contains("Untitled session"));
    }

    #[test]
    fn json_format_shapes_records() {
        let out = format_json(&[row("s-1", "t")]);
        assert!(out.starts_with("[\n  {\n    \"id\": \"s-1\""));
        assert!(out.contains("\"projectId\": \"p\""));
        assert!(out.ends_with("}]"));
    }

    #[test]
    fn pager_only_for_interactive_table_without_limit() {
        let input = ListInput { max_count: None, format: "table".into() };
        assert!(use_pager(&input, true));
        assert!(!use_pager(&input, false));
        assert!(!use_pager(&ListInput { max_count: Some(5), format: "table".into() }, true));
        assert!(!use_pager(&ListInput { max_count: None, format: "json".into() }, true));
    }

    #[test]
    fn empty_table_prints_nothing() {
        let status = run(&ListInput { max_count: None, format: "table".into() }, true, || Ok(vec![]), |_| true);
        assert_eq!(status, 0);
    }
}
