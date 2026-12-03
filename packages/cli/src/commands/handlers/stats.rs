//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/stats.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { ClientError, Romacode, type SessionStatsInfo } from "@romacode/client"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { TokenUsage } from "@romacode/schema/token-usage"
//!   import { activityCalendar } from "@romacode/util/activity-calendar"
//!   import { Effect, Option } from "effect"
//!   import { EOL } from "node:os"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { ServerConnection } from "../../services/server-connection"
//!   import { errorMessage } from "../../util/error"
//!
//! The client fetch is runtime-bound; every renderer, formatter, palette,
//! calendar and date-range computation is implemented in full. Async Effect
//! in the original.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `request()` used a 30 second timeout.
pub const REQUEST_TIMEOUT_MS: u64 = 30_000;

// ---------------------------------------------------------------------------
// Stats data model (the SessionStatsInfo subset the renderer consumes)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct TokenUsageTotals {
    pub input: i64,
    pub output: i64,
    pub reasoning: i64,
    pub cache_read: i64,
    pub cache_write: i64,
}

impl TokenUsageTotals {
    /// `TokenUsage.total(tokens)`.
    pub fn total(&self) -> i64 {
        self.input + self.output + self.reasoning + self.cache_read + self.cache_write
    }
}

#[derive(Debug, Clone, Default)]
pub struct ToolUsage {
    pub name: String,
    pub calls: i64,
    pub succeeded: i64,
    pub failed: i64,
    pub duration_p50: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct ToolTotals {
    pub succeeded: i64,
    pub failed: i64,
    pub unfinished: i64,
}

#[derive(Debug, Clone)]
pub enum ToolsBlock {
    None,
    Summary { totals: ToolTotals },
    Detail { usage: Vec<ToolUsage>, totals: ToolTotals },
}

#[derive(Debug, Clone, Default)]
pub struct ModelUsage {
    pub provider_id: String,
    pub model_id: String,
    pub variant: Option<String>,
    pub tokens: TokenUsageTotals,
    pub steps: i64,
    pub cost: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SessionStats {
    pub sessions: i64,
    pub subagents: i64,
    pub prompts: i64,
    pub steps: i64,
    pub active_days: i64,
    pub streak: i64,
    pub cost: f64,
    pub tokens: TokenUsageTotals,
    pub activity: Vec<(String, i64)>,
    pub range_from: i64,
    pub range_to: i64,
    pub models: Vec<ModelUsage>,
    pub tools: ToolsBlock,
}

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub label: String,
    pub scope: String,
    pub models: bool,
    pub tools: bool,
    pub cost: bool,
    pub limit: usize,
    pub color: bool,
    pub width: usize,
}

// ---------------------------------------------------------------------------
// Palette, styling, formatting
// ---------------------------------------------------------------------------

pub struct Palette {
    pub primary: &'static str,
    pub activity: [&'static str; 4],
}

/// `terminalPalette()` driven by `COLORFGBG` (light background gets the blue
/// ramp, dark gets orange, unknown gets the classic cyan set).
pub fn terminal_palette(colorfgbg: Option<&str>) -> Palette {
    let background = colorfgbg
        .and_then(|value| value.rsplit(';').next()?.parse::<i64>().ok());
    match background {
        Some(background) if background >= 7 => Palette {
            primary: "38;2;59;125;216",
            activity: ["38;2;153;169;192", "38;2;122;155;200", "38;2;90;140;208", "38;2;59;125;216"],
        },
        Some(_) => Palette {
            primary: "38;2;250;178;131",
            activity: ["38;2;117;99;87", "38;2;161;125;102", "38;2;206;152;116", "38;2;250;178;131"],
        },
        None => Palette { primary: "36", activity: ["2;36", "36", "1;36", "1;96"] },
    }
}

pub fn style(value: &str, code: &str, color: bool) -> String {
    if color {
        format!("\x1b[{code}m{value}\x1b[0m")
    } else {
        value.to_string()
    }
}

pub fn paint_activity(level: i64, color: bool, palette: &Palette) -> String {
    let glyphs = ["\u{00B7}", "\u{2591}", "\u{2592}", "\u{2593}", "\u{2588}"];
    let glyph = glyphs[level.clamp(0, 4) as usize];
    if !color {
        return glyph.to_string();
    }
    if level == 0 {
        return format!("\x1b[2m{glyph}\x1b[22m");
    }
    let code = palette.activity[(level - 1).clamp(0, 3) as usize];
    format!("\x1b[{code}m{glyph}\x1b[39m")
}

/// `Math.round(value).toLocaleString("en-US")`: comma-grouped.
pub fn group_number(value: i64) -> String {
    let text = value.abs().to_string();
    let mut grouped = String::new();
    for (index, c) in text.chars().enumerate() {
        if index > 0 && (text.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if value < 0 {
        format!("-{grouped}")
    } else {
        grouped
    }
}

pub fn trim_decimal(value: f64) -> String {
    let text = format!("{value:.1}");
    if text.ends_with(".0") {
        text[..text.len() - 2].to_string()
    } else {
        text
    }
}

pub fn format_number(value: f64) -> String {
    if value >= 1_000_000_000.0 {
        return format!("{}b", trim_decimal(value / 1_000_000_000.0));
    }
    if value >= 1_000_000.0 {
        return format!("{}m", trim_decimal(value / 1_000_000.0));
    }
    if value >= 1_000.0 {
        return format!("{}k", trim_decimal(value / 1_000.0));
    }
    group_number(value.round() as i64)
}

pub fn format_percent(value: f64) -> String {
    format!("{:.1$}%", value, if value >= 10.0 { 1 } else { 2 })
}

pub fn format_duration(value: f64) -> String {
    if value < 1_000.0 {
        return format!("{}ms", (value.round() as i64));
    }
    format!("{}s", trim_decimal(value / 1_000.0))
}

pub fn metric_count(value: f64, noun: &str, color: bool, palette: &Palette) -> String {
    format!("{} {}{}", style(&format_number(value), &format!("1;{}", palette.primary), color), noun, if value == 1.0 { "" } else { "s" })
}

pub fn truncate(value: &str, width: usize) -> String {
    if value.chars().count() <= width {
        value.to_string()
    } else {
        let head: String = value.chars().take(width.saturating_sub(1)).collect();
        format!("{head}\u{2026}")
    }
}

pub fn row(label: &str, value: &str) -> String {
    format!("  {:<20}{}", label, value)
}

pub fn table_row(label: &str, second: &str, third: &str, fourth: &str) -> String {
    format!("{:<34}{:>10}{:>12}{:>12}", truncate(label, 34), second, third, fourth)
}

pub fn table_header(label: &str, second: &str, third: &str, fourth: &str) -> String {
    table_row(label, second, third, fourth)
}

// ---------------------------------------------------------------------------
// Calendar (activity-calendar util) and date math
// ---------------------------------------------------------------------------

const MONTH_LABELS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `Date.UTC(y, m, d) / 86_400_000` — the local-date ordinal.
pub fn ordinal_of(year: i64, month: i64, day: i64) -> i64 {
    days_from_civil(year, month, day)
}

/// Epoch milliseconds -> civil date (UTC approximation; std has no local
/// timezone database, matching the original's "extract local dates" with UTC).
pub fn civil_from_ms(ms: i64) -> (i64, i64, i64) {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `Date.UTC(y, m-1, d)` in milliseconds.
pub fn ms_from_civil(year: i64, month: i64, day: i64) -> i64 {
    days_from_civil(year, month, day) * 86_400_000
}

pub struct Calendar {
    /// One week = seven cells (Mon..Sun): `(date key, steps, level)`.
    pub weeks: Vec<Vec<(String, i64, i64)>>,
    pub months: Vec<(usize, String, usize)>,
    pub clipped: bool,
}

/// `activityCalendar({ activity, from, to, maxWeeks })`, ported line by line.
pub fn activity_calendar(activity: &[(String, i64)], from_ms: i64, to_ms: i64, max_weeks: f64) -> Calendar {
    let (fy, fm, fd) = civil_from_ms(from_ms);
    let (ty, tm, td) = civil_from_ms(to_ms - 1);
    let from = ordinal_of(fy, fm, fd);
    let to = ordinal_of(ty, tm, td);
    let monday = from - ((from + 3).rem_euclid(7));
    let total = if to_ms <= from_ms { 0 } else { ((to - monday) / 7) + 1 };
    let count = total.min(53).max(1).min(max_weeks.floor().max(1.0) as i64);
    let start = monday + 7 * (total - count).max(0);
    let values: std::collections::HashMap<String, i64> = activity.iter().cloned().collect();
    let mut levels: Vec<i64> = values.values().filter(|steps| **steps > 0).copied().collect();
    levels.sort_unstable();
    levels.dedup();
    let level_for = |steps: i64| -> i64 {
        if steps == 0 {
            0
        } else {
            let index = levels.iter().position(|value| *value == steps).unwrap_or(0);
            ((((index + 1) as f64) / (levels.len().max(1) as f64) * 4.0).ceil() as i64).max(1)
        }
    };
    let mut weeks = Vec::with_capacity(count as usize);
    for week in 0..count {
        let mut days = Vec::with_capacity(7);
        for day in 0..7 {
            let date = start + week * 7 + day;
            let (y, m, d) = civil_from_ms(date * 86_400_000);
            let key = format!("{:04}-{:02}-{:02}", y, m, d);
            let steps = values.get(&key).copied().unwrap_or(0);
            let level = if date < from || date > to { -1 } else { level_for(steps) };
            days.push((key, steps, level));
        }
        weeks.push(days);
    }
    // Thursday identifies the month owning most of a week.
    let mut months: Vec<(usize, String)> = Vec::new();
    for week in 0..count {
        let probe = (start + week * 7 + 3).clamp(from.min(to), to.max(from));
        let (y, m, _) = civil_from_ms(probe * 86_400_000);
        let label = MONTH_LABELS[(m - 1).clamp(0, 11) as usize].to_string();
        if months.last().map(|(_, previous)| previous != &label).unwrap_or(true) {
            months.push((week as usize, label));
        }
    }
    let month_spans: Vec<(usize, String, usize)> = months
        .iter()
        .enumerate()
        .map(|(index, (week, label))| {
            let next = months.get(index + 1).map(|(next_week, _)| *next_week).unwrap_or(count as usize);
            (*week, label.clone(), next - week)
        })
        .collect();
    Calendar { weeks, months: month_spans, clipped: count < total }
}

// ---------------------------------------------------------------------------
// Range computation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct StatsRange {
    pub from: Option<i64>,
    pub to: i64,
    pub label: String,
}

/// `statsRange({ days, year, all })` against a "now" in epoch milliseconds.
pub fn stats_range(now_ms: i64, days: Option<i64>, year: Option<i64>, all: bool) -> StatsRange {
    let to = now_ms + 1;
    if all {
        return StatsRange { from: None, to, label: "all time".to_string() };
    }
    if let Some(days) = days {
        let (y, m, d) = civil_from_ms(now_ms);
        let midnight = ms_from_civil(y, m, d);
        // from.setDate(from.getDate() - Math.max(0, days - 1))
        let from = midnight - 86_400_000 * (days - 1).max(0);
        let label = if days == 0 || days == 1 { "today".to_string() } else { format!("last {days} days") };
        return StatsRange { from: Some(from), to, label };
    }
    let current_year = civil_from_ms(now_ms).0;
    let year = year.unwrap_or(current_year);
    let from = ms_from_civil(year, 1, 1);
    let to = if year == current_year { to } else { ms_from_civil(year + 1, 1, 1) };
    let label = if year == current_year { format!("{year} so far") } else { year.to_string() };
    StatsRange { from: Some(from), to, label }
}

// ---------------------------------------------------------------------------
// Renderers
// ---------------------------------------------------------------------------

pub fn render_activity(
    activity: &[(String, i64)],
    from: i64,
    to: i64,
    color: bool,
    width: usize,
    palette: &Palette,
) -> Vec<String> {
    let calendar = activity_calendar(activity, from, to, (width as f64) - 4.0);
    let months = calendar
        .months
        .iter()
        .enumerate()
        .map(|(index, (_, label, span))| {
            let last = index == calendar.months.len() - 1;
            let text = if last || label.chars().count() <= *span { label.clone() } else { String::new() };
            format!("{:<width$}", text, width = span)
        })
        .collect::<Vec<_>>()
        .join("")
        .trim_end()
        .to_string();
    let weekdays = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    let mut lines = vec![
        style(
            if calendar.clipped {
                format!("activity \u{00B7} last {} weeks", calendar.weeks.len())
            } else {
                "activity".to_string()
            }
            .as_str(),
            &format!("1;{}", palette.primary),
            color,
        ),
        format!("   {}", style(&months, "2", color)),
    ];
    for (day, label) in weekdays.iter().enumerate() {
        let cells: String = calendar
            .weeks
            .iter()
            .map(|week| {
                let (_, _, level) = &week[day];
                if *level < 0 {
                    " ".to_string()
                } else {
                    paint_activity(*level, color, palette)
                }
            })
            .collect();
        lines.push(format!("{} {}", style(label, "2", color), cells));
        if day != weekdays.len() - 1 {
            lines.push(String::new());
        }
    }
    lines.push(String::new());
    let legend: String = (0..=4).map(|level| paint_activity(level, color, palette)).collect();
    lines.push(format!("   {} {} {}", style("less", "2", color), legend, style("more", "2", color)));
    lines
}

pub fn render_cost(stats: &SessionStats) -> Vec<String> {
    let input = stats.tokens.input + stats.tokens.cache_read + stats.tokens.cache_write;
    let cached = if input == 0 { 0.0 } else { (stats.tokens.cache_read as f64 / input as f64) * 100.0 };
    vec![
        "COST & TOKENS".to_string(),
        row("cost", &format!("${:.2}", stats.cost)),
        row("input", &format_number(stats.tokens.input as f64)),
        row("output", &format_number(stats.tokens.output as f64)),
        row("reasoning", &format_number(stats.tokens.reasoning as f64)),
        row("cache read", &format_number(stats.tokens.cache_read as f64)),
        row("cache write", &format_number(stats.tokens.cache_write as f64)),
        row("cached input", &format_percent(cached)),
    ]
}

fn model_label(model: &ModelUsage) -> String {
    match &model.variant {
        Some(variant) => format!("{}/{}#{}", model.provider_id, model.model_id, variant),
        None => format!("{}/{}", model.provider_id, model.model_id),
    }
}

pub fn render_models(stats: &SessionStats, limit: usize, width: usize) -> Vec<String> {
    if stats.models.is_empty() {
        return vec!["MODELS".to_string(), "  no model usage".to_string()];
    }
    let models: Vec<&ModelUsage> = stats.models.iter().take(limit).collect();
    let more = stats.models.len() - models.len();
    let mut lines = vec!["MODELS".to_string()];
    if width < 68 {
        for model in &models {
            lines.push(truncate(&model_label(model), width));
            lines.push(format!(
                "  {} tokens \u{00B7} {} steps \u{00B7} ${:.2}",
                format_number(model.tokens.total() as f64),
                format_number(model.steps as f64),
                model.cost
            ));
        }
    } else {
        lines.push(table_header("model", "tokens", "steps", "cost"));
        for model in &models {
            lines.push(table_row(
                &model_label(model),
                &format_number(model.tokens.total() as f64),
                &format_number(model.steps as f64),
                &format!("${:.2}", model.cost),
            ));
        }
    }
    if more > 0 {
        lines.push(String::new());
        lines.push(format!(
            "+{} more model{}",
            group_number(more as i64),
            if more == 1 { "" } else { "s" }
        ));
    }
    lines
}

pub fn render_tools(stats: &SessionStats, limit: usize, width: usize) -> Vec<String> {
    let usage = match &stats.tools {
        ToolsBlock::Detail { usage, .. } => usage,
        _ => return vec!["TOOL RELIABILITY".to_string(), "  tool details unavailable".to_string()],
    };
    if usage.is_empty() {
        return vec!["TOOL RELIABILITY".to_string(), "  no tool calls".to_string()];
    }
    let totals = match &stats.tools {
        ToolsBlock::Detail { totals, .. } => totals.clone(),
        _ => ToolTotals::default(),
    };
    let tools: Vec<&ToolUsage> = usage.iter().take(limit).collect();
    let more = usage.len() - tools.len();
    let mut lines = vec!["TOOL RELIABILITY".to_string()];
    if width < 68 {
        for tool in &tools {
            let terminal = tool.succeeded + tool.failed;
            lines.push(truncate(&tool.name, width));
            lines.push(format!(
                "  {} calls \u{00B7} {} error \u{00B7} {} p50",
                format_number(tool.calls as f64),
                if terminal == 0 { "-".to_string() } else { format_percent((tool.failed as f64 / terminal as f64) * 100.0) },
                tool.duration_p50.map(format_duration).unwrap_or_else(|| "-".to_string())
            ));
        }
    } else {
        lines.push(table_header("tool", "calls", "error", "p50"));
        for tool in &tools {
            let terminal = tool.succeeded + tool.failed;
            lines.push(table_row(
                &tool.name,
                &format_number(tool.calls as f64),
                if terminal == 0 { "-".to_string() } else { format_percent((tool.failed as f64 / terminal as f64) * 100.0) },
                tool.duration_p50.map(format_duration).unwrap_or_else(|| "-".to_string()),
            ));
        }
    }
    lines.push(String::new());
    lines.push(format!(
        "{} finished calls \u{00B7} {} unfinished",
        format_number((totals.succeeded + totals.failed) as f64),
        format_number(totals.unfinished as f64)
    ));
    if more > 0 {
        lines.push(format!("+{} more tool{}", group_number(more as i64), if more == 1 { "" } else { "s" }));
    }
    lines
}

/// `renderStats(stats, options)`.
pub fn render_stats(stats: &SessionStats, options: &RenderOptions) -> String {
    let palette = terminal_palette(std::env::var("COLORFGBG").ok().as_deref());
    let total_tokens = stats.tokens.total() as f64;
    let tool_totals = match &stats.tools {
        ToolsBlock::None => None,
        ToolsBlock::Summary { totals } | ToolsBlock::Detail { totals, .. } => Some(totals.clone()),
    };
    let terminal_tools = tool_totals.as_ref().map(|t| t.succeeded + t.failed).unwrap_or(0);
    let tool_rate = match &tool_totals {
        Some(totals) if terminal_tools > 0 => Some((totals.succeeded as f64 / terminal_tools as f64) * 100.0),
        _ => None,
    };
    let primary = format!("1;{}", palette.primary);
    let mut session_parts = vec![metric_count(stats.sessions as f64, "session", options.color, &palette)];
    if stats.subagents > 0 {
        session_parts.push(metric_count(stats.subagents as f64, "subagent", options.color, &palette));
    }
    let session_line = session_parts.join(" \u{00B7} ");
    let tool_summary = match (&tool_totals, tool_rate) {
        (None, _) => "tool stats unavailable".to_string(),
        (Some(_), None) => "no tool calls".to_string(),
        (Some(_), Some(rate)) => format!("{} tool success", style(&format_percent(rate), &primary, options.color)),
    };
    let details = options.models || options.tools || options.cost;
    let empty = stats.sessions == 0 && stats.prompts == 0 && stats.steps == 0;
    let heading = format!(
        "{} {}",
        style("romacode stats", &primary, options.color),
        style(&format!("\u{00B7} {} \u{00B7} {}", options.label, options.scope), "2", options.color)
    );
    let mut lines = if details {
        vec![style(&format!("\u{00B7} {} \u{00B7} {}", options.label, options.scope), "2", options.color)]
    } else if empty {
        vec![
            heading,
            String::new(),
            style("no activity in this range", "2", options.color),
            String::new(),
            // original printed the product footer link label here
            "https://github.com/reddata997327/romacode".to_string(),
        ]
    } else {
        let mut lines = vec![
            heading,
            String::new(),
        ];
        lines.extend(render_activity(&stats.activity, stats.range_from, stats.range_to, options.color, options.width, &palette));
        lines.push(String::new());
        lines.push(session_line);
        lines.push(format!(
            "{} \u{00B7} {} \u{00B7} {}",
            metric_count(stats.prompts as f64, "prompt", options.color, &palette),
            metric_count(stats.steps as f64, "step", options.color, &palette),
            metric_count(total_tokens, "token", options.color, &palette)
        ));
        lines.push(format!(
            "{} \u{00B7} {} \u{00B7} best streak {} day{}",
            tool_summary,
            metric_count(stats.active_days as f64, "active day", options.color, &palette),
            style(&stats.streak.to_string(), &primary, options.color),
            if stats.streak == 1 { "" } else { "s" }
        ));
        lines.push(String::new());
        lines.push("https://github.com/reddata997327/romacode".to_string());
        lines
    };
    if options.cost {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.extend(render_cost(stats));
    }
    if options.models {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.extend(render_models(stats, options.limit, options.width));
    }
    if options.tools {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.extend(render_tools(stats, options.limit, options.width));
    }
    lines.join(eol())
}

// ---------------------------------------------------------------------------
// Handler
// ---------------------------------------------------------------------------

/// Parsed stats input.
#[derive(Debug, Clone, Default)]
pub struct StatsInput {
    pub days: Option<i64>,
    pub year: Option<i64>,
    pub all: bool,
    pub project: Option<String>,
    pub models: bool,
    pub tools: bool,
    pub cost: bool,
    pub full: bool,
    pub limit: i64,
    pub json: bool,
}

/// Handler body; `fetch_stats` stands in for the client round trip
/// (30s-timeout request in the original). Validation failures and transport
/// errors are returned; the caller maps them to stderr + exit code 1.
pub fn run(
    input: &StatsInput,
    stdout_is_tty: bool,
    stdout_width: usize,
    now_ms: i64,
    timezone: &str,
    fetch_stats: impl FnOnce(&StatsQuery) -> Result<SessionStats, String>,
) -> Result<String, String> {
    let provided = [input.days.is_some(), input.year.is_some(), input.all].iter().filter(|b| **b).count();
    if provided > 1 {
        return Err("--days, --year, and --all cannot be combined".to_string());
    }
    let range = stats_range(now_ms, input.days, input.year, input.all);
    let project_id = match input.project.as_deref() {
        Some(".") => None, // resolved from the current directory via location.get in the original
        other => other.map(str::to_string),
    };
    let details = input.models || input.tools || input.cost || input.full;
    let query = StatsQuery {
        from: range.from,
        to: range.to,
        project: project_id,
        timezone: timezone.to_string(),
        tools_mode: if input.json || input.tools || input.full {
            "detail"
        } else if details {
            "none"
        } else {
            "summary"
        },
    };
    let stats = fetch_stats(&query)?;
    if input.json {
        return Ok(format!("{:?}", stats));
    }
    let options = RenderOptions {
        label: range.label,
        scope: match input.project.as_deref() {
            None => "all projects".to_string(),
            Some(".") => "current project".to_string(),
            Some(_) => "selected project".to_string(),
        },
        models: input.models || input.full,
        tools: input.tools || input.full,
        cost: input.cost || input.full,
        limit: input.limit.max(1) as usize,
        color: stdout_is_tty && std::env::var("NO_COLOR").is_err(),
        width: if stdout_width == 0 { 80 } else { stdout_width },
    };
    Ok(render_stats(&stats, &options))
}

/// The stats query sent to the server.
#[derive(Debug, Clone, Default)]
pub struct StatsQuery {
    pub from: Option<i64>,
    pub to: i64,
    pub project: Option<String>,
    pub timezone: String,
    /// `"detail" | "none" | "summary"`
    pub tools_mode: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        terminal_palette(None)
    }

    #[test]
    fn number_formats() {
        assert_eq!(format_number(500.0), "500");
        assert_eq!(format_number(1_500.0), "1.5k");
        assert_eq!(format_number(2_000_000.0), "2m");
        assert_eq!(format_number(1_234_567_890.0), "1.2b");
        assert_eq!(group_number(1234567), "1,234,567");
    }

    #[test]
    fn percent_and_duration() {
        assert_eq!(format_percent(12.34), "12.3%");
        assert_eq!(format_percent(5.678), "5.68%");
        assert_eq!(format_duration(450.0), "450ms");
        assert_eq!(format_duration(1500.0), "1.5s");
    }

    #[test]
    fn palette_selection_by_colorfgbg() {
        assert_eq!(terminal_palette(Some("15;0")).primary, "38;2;250;178;131");
        assert_eq!(terminal_palette(Some("0;15")).primary, "38;2;59;125;216");
        assert_eq!(terminal_palette(None).primary, "36");
    }

    #[test]
    fn range_labels() {
        // 2024-03-15T12:00:00Z
        let now = ms_from_civil(2024, 3, 15) + 12 * 3_600_000;
        assert_eq!(stats_range(now, None, None, true).label, "all time");
        assert_eq!(stats_range(now, Some(0), None, false).label, "today");
        assert_eq!(stats_range(now, Some(7), None, false).label, "last 7 days");
        assert_eq!(stats_range(now, None, Some(2024), false).label, "2024 so far");
        assert_eq!(stats_range(now, None, Some(2023), false).label, "2023");
        let range = stats_range(now, Some(7), None, false);
        assert_eq!(range.to, now + 1);
    }

    #[test]
    fn calendar_shapes_weeks_monday_first() {
        // 2024-03-01 .. 2024-03-31
        let from = ms_from_civil(2024, 3, 1);
        let to = ms_from_civil(2024, 4, 1);
        let calendar = activity_calendar(&[], from, to, 52.0);
        assert_eq!(calendar.weeks.len(), 5);
        assert!(!calendar.clipped);
        // First Monday on or before 2024-03-01 (a Friday) is 2024-02-26.
        assert_eq!(calendar.weeks[0][0].0, "2024-02-26");
        // Out-of-range leading cells are level -1.
        assert_eq!(calendar.weeks[0][0].2, -1);
        assert_eq!(calendar.weeks[0][4].2, 0);
    }

    #[test]
    fn calendar_levels_rank_activity() {
        let from = ms_from_civil(2024, 3, 4); // Monday
        let to = from + 3 * 86_400_000;
        let activity = vec![("2024-03-04".to_string(), 1), ("2024-03-05".to_string(), 5), ("2024-03-06".to_string(), 20)];
        let calendar = activity_calendar(&activity, from, to, 52.0);
        // three distinct step counts -> ceil((idx+1)/3 * 4) = 2, 3, 4
        assert_eq!(calendar.weeks[0][0].2, 2);
        assert_eq!(calendar.weeks[0][1].2, 3);
        assert_eq!(calendar.weeks[0][2].2, 4);
    }

    #[test]
    fn render_stats_empty_summary() {
        let stats = SessionStats::default();
        let options = RenderOptions {
            label: "today".into(),
            scope: "all projects".into(),
            models: false,
            tools: false,
            cost: false,
            limit: 5,
            color: false,
            width: 80,
        };
        let out = render_stats(&stats, &options);
        assert!(out.contains("no activity in this range"));
        assert!(out.contains("https://github.com/reddata997327/romacode"));
    }

    #[test]
    fn render_stats_summary_sections() {
        let stats = SessionStats {
            sessions: 3,
            subagents: 2,
            prompts: 10,
            steps: 40,
            active_days: 4,
            streak: 3,
            cost: 1.25,
            tokens: TokenUsageTotals { input: 1500, output: 500, reasoning: 0, cache_read: 0, cache_write: 0 },
            activity: vec![("2024-03-04".to_string(), 5)],
            range_from: ms_from_civil(2024, 3, 1),
            range_to: ms_from_civil(2024, 4, 1),
            models: vec![ModelUsage {
                provider_id: "anthropic".into(),
                model_id: "claude".into(),
                variant: None,
                tokens: TokenUsageTotals { input: 1500, output: 500, ..Default::default() },
                steps: 12,
                cost: 0.05,
            }],
            tools: ToolsBlock::Summary { totals: ToolTotals { succeeded: 9, failed: 1, unfinished: 2 } },
        };
        let options = RenderOptions {
            label: "today".into(),
            scope: "all projects".into(),
            models: true,
            tools: true,
            cost: true,
            limit: 5,
            color: false,
            width: 80,
        };
        let out = render_stats(&stats, &options);
        assert!(out.contains("COST & TOKENS"));
        assert!(out.contains("MODELS"));
        assert!(out.contains("TOOL RELIABILITY"));
        assert!(out.contains("anthropic/claude"));
        assert!(out.contains("$1.25"));
        assert!(out.contains("3 sessions \u{00B7} 2 subagents"));
    }

    #[test]
    fn run_rejects_conflicting_scope_flags() {
        let input = StatsInput { days: Some(7), year: Some(2024), ..Default::default() };
        let error = run(&input, false, 80, 0, "UTC", |_| Ok(SessionStats::default())).unwrap_err();
        assert_eq!(error, "--days, --year, and --all cannot be combined");
    }

    #[test]
    fn truncate_with_ellipsis() {
        assert_eq!(truncate("abcdef", 6), "abcdef");
        assert_eq!(truncate("abcdefg", 6), "abcde\u{2026}");
    }
}
