//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/devtools-bar.tsx`.
//!
//! The debug bar: Server / UI / Theme / Tools / Experiments items, expandable
//! 42-wide panels above the bar, braille process graphs, runtime status
//! sampling and the debug snapshot dump. The pure exported helpers
//! (`runtimeStatus`, `statusIcon`, `connectionIndicator`, `brailleGraph`)
//! are ported exactly.
//!
// Original imports (mapped to crate modules):
//   import { CliRenderEvents, TextAttributes, type Renderable } from "@romatui/core"
//   import { TimeToFirstDraw, useRenderer, useTerminalDimensions } from "@romatui/solid"
//   import { open } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import path from "node:path"
//   import { monitorEventLoopDelay } from "node:perf_hooks"
//   import { createMemo, createResource, createSignal, For, onCleanup, onMount, Show, type ParentProps } from "solid-js"
//   import { useClient } from "../context/client"
//   import { useConfig } from "../config"
//   import { useData } from "../context/data"
//   import { useLocation } from "../context/location"
//   import { useRoute } from "../context/route"
//   import { Keymap } from "../context/keymap"
//   import { useTheme, useThemes } from "../context/theme"
//   import { DevTools } from "../devtools"
//   import { useDialog } from "../ui/dialog"
//   import { DialogExperiments } from "./dialog-experiments"
//   import { usePlugin } from "../plugin/context"
//   import { errorMessage } from "../util/error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::PathBuf;

use crate::app::Buffer;
use crate::theme::color::Rgba;
use crate::theme::component::ComponentTheme;

const GRAPH_WIDTH: usize = 23;
const SAMPLE_INTERVAL_MILLISECONDS: u64 = 2_000;
const SAMPLE_RETENTION_MILLISECONDS: u64 = 30_000;
const STATUS_WINDOW_MILLISECONDS: u64 = 6_000;

/// `Panel` - the expandable panel ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Server,
    Theme,
    Tools,
    Ui,
}

/// `ProcessSample` - one frontend sample.
#[derive(Debug, Clone, Copy)]
pub struct ProcessSample {
    pub cpu: f64,
    /// Resident bytes.
    pub memory: f64,
    /// Event-loop p99 delay in ms.
    pub delay: f64,
    pub time: u64,
}

/// `RuntimeStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeStatus {
    Normal,
    Medium,
    High,
}

/// Server connection view for the indicator + panel rows.
#[derive(Debug, Clone, Default)]
pub struct ServerInfo {
    pub connected: bool,
    pub attempt: u32,
    pub last_error: Option<String>,
    pub version: Option<String>,
    pub pid: Option<u32>,
    pub address: Option<String>,
}

/// Theme view the bar reads (`useThemes()`).
#[derive(Debug, Clone, Default)]
pub struct ThemesView {
    pub selected: String,
    pub mode: String,
    pub supports_dark: bool,
    pub supports_light: bool,
    /// Theme performance entries (`group.id === "theme-performance"`).
    pub performance: Vec<(String, String)>,
}

/// Devtools entries grouped below the render actions.
#[derive(Debug, Clone, Default)]
pub struct DevtoolsGroup {
    pub id: String,
    pub title: String,
    pub entries: Vec<(String, String)>,
}

/// `DevToolsBar` state.
pub struct DevToolsBar {
    pub open: bool,
    pub panel: Option<Panel>,
    pub server: ServerInfo,
    pub themes: ThemesView,
    pub groups: Vec<DevtoolsGroup>,
    pub frontendSamples: Vec<ProcessSample>,
    pub debugOverlay: bool,
    /// `config.debug.timing`.
    pub timing: bool,
    /// `config.debug.turn_tokens` (`bool | "verbose"`).
    pub turnTokens: Option<bool>,
    pub turnTokensVerbose: bool,
    pub dumping: bool,
    pub dumpPath: Option<String>,
    pub dumpError: Option<String>,
}

impl DevToolsBar {
    pub fn new() -> DevToolsBar {
        DevToolsBar {
            open: false,
            panel: None,
            server: ServerInfo::default(),
            themes: ThemesView::default(),
            groups: Vec::new(),
            frontendSamples: Vec::new(),
            debugOverlay: false,
            timing: false,
            turnTokens: None,
            turnTokensVerbose: false,
            dumping: false,
            dumpPath: None,
            dumpError: None,
        }
    }

    /// `toggle(next)` / `close()`.
    pub fn toggle(&mut self, next: Panel) {
        if self.panel == Some(next) {
            self.close();
            return;
        }
        self.panel = Some(next);
    }

    pub fn close(&mut self) {
        self.panel = None;
    }

    /// `nextMode()` / `canSwitchMode()`.
    pub fn nextMode(&self) -> &'static str {
        if self.themes.mode == "dark" {
            "light"
        } else {
            "dark"
        }
    }

    pub fn canSwitchMode(&self) -> bool {
        match self.nextMode() {
            "dark" => self.themes.supports_dark,
            _ => self.themes.supports_light,
        }
    }

    pub fn runtime(&self) -> RuntimeStatus {
        runtimeStatus(&self.frontendSamples)
    }

    /// `dump()` - writes the debug snapshot JSON to a unique temp file
    /// (mode 0600 upstream); the payload sections are kept in the same order.
    pub fn dump(&mut self, sessionID: Option<&str>) -> Result<String, String> {
        self.dumping = true;
        self.dumpPath = None;
        self.dumpError = None;
        let mut payload = String::from("{\n");
        payload.push_str(&format!(
            "  \"backend\": {{\"connected\": {}, \"version\": {}, \"pid\": {}}},\n",
            self.server.connected,
            opt_str(&self.server.version),
            opt_num(&self.server.pid.map(|pid| pid.to_string()))
        ));
        if let Some(sessionID) = sessionID {
            payload.push_str(&format!("  \"session\": {{\"id\": \"{sessionID}\"}},\n"));
        } else {
            payload.push_str("  \"session\": null,\n");
        }
        payload.push_str("  \"events\": [],\n");
        payload.push_str("  \"mcp\": {\"servers\": [], \"resources\": []},\n");
        payload.push_str("  \"plugins\": {\"ready\": true, \"list\": []},\n");
        payload.push_str(&format!(
            "  \"theme\": {{\"name\": \"{}\", \"mode\": \"{}\"}}\n",
            self.themes.selected, self.themes.mode
        ));
        payload.push('}');

        let file = PathBuf::from(std::env::temp_dir()).join(format!(
            "romacode-debug-{}.json",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.as_millis())
                .unwrap_or(0)
        ));
        match std::fs::write(&file, payload + "\n") {
            Ok(()) => {
                self.dumpPath = Some(file.to_string_lossy().to_string());
                self.dumping = false;
                Ok(self.dumpPath.clone().unwrap())
            }
            Err(error) => {
                self.dumpError = Some(error.to_string());
                self.dumping = false;
                Err(self.dumpError.clone().unwrap_or_default())
            }
        }
    }

    /// `sample()` - retention window trim; CPU/delay values come from the host.
    pub fn sample(&mut self, sample: ProcessSample) {
        self.frontendSamples.retain(|old| old.time >= sample.time.saturating_sub(SAMPLE_RETENTION_MILLISECONDS));
        self.frontendSamples.push(sample);
    }

    /// The one-row bar: item labels with status glyphs, panel drawn below.
    pub fn render(&self, buf: &mut Buffer, y: usize, theme: &ComponentTheme) {
        if !self.open {
            return;
        }
        let clear = Rgba::transparent();
        let dimmed = theme.decrease(theme.background("base"), 1.0);
        buf.fill(0, y, buf.width, 1, dimmed);
        let muted = theme.text("muted");
        let focused = theme.text("action.primary.$focused");

        let server_indicator = connectionIndicator(
            if self.server.connected {
                "connected"
            } else if self.server.attempt > 0 {
                "reconnecting"
            } else {
                "connecting"
            },
            self.server.attempt,
        );
        let runtime = self.runtime();
        let items: [(&str, &str, bool); 4] = [
            ("server", server_indicator.icon, self.panel == Some(Panel::Server)),
            ("ui", statusIcon(runtime), self.panel == Some(Panel::Ui)),
            ("theme", "", self.panel == Some(Panel::Theme)),
            ("tools", "", self.panel == Some(Panel::Tools)),
        ];
        let mut x = 1usize;
        for (label, glyph, active) in items {
            let fg = if active { focused } else { muted };
            if !glyph.is_empty() {
                x = buf.text(x, y, glyph, fg, clear, false);
                x = buf.text(x, y, " ", fg, clear, false);
            }
            x = buf.text(x, y, label, fg, clear, false);
            x += 2;
        }
        buf.text(x, y, "experiments", muted, clear, false);
        if self.timing {
            buf.text(buf.width.saturating_sub(24), y, "Time to first draw", muted, clear, false);
        }
        if let Some(panel) = self.panel {
            self.render_panel(buf, y, panel, theme);
        }
    }

    /// `PanelBox` - the 42-wide raised panel above the active bar item.
    fn render_panel(&self, buf: &mut Buffer, bar_y: usize, panel: Panel, theme: &ComponentTheme) {
        let w = 42.min(buf.width);
        let h = 12.min(bar_y);
        let y = bar_y.saturating_sub(h);
        let title = match panel {
            Panel::Server => "Server",
            Panel::Ui => "UI",
            Panel::Theme => "Theme",
            Panel::Tools => "Tools",
        };
        buf.fill(0, y, w, h, theme.background("raised.base"));
        buf.text(2, y + 1, title, theme.text("base"), Rgba::transparent(), true);
        let base = theme.text("base");
        let muted = theme.text("muted");
        let error = theme.feedback("error");
        let mut row = y + 3;
        let mut line = |buf: &mut Buffer, label: &str, value: &str, value_color: Rgba| {
            buf.text(2, row, label, muted, Rgba::transparent(), false);
            buf.text(w.saturating_sub(2 + value.chars().count()).max(10), row, value, value_color, Rgba::transparent(), false);
            row += 1;
        };
        match panel {
            Panel::Server => {
                line(buf, "Status", if self.server.connected { "Connected" } else { "connecting" }, base);
                if self.server.attempt > 0 {
                    line(buf, "Reconnect", &self.server.attempt.to_string(), base);
                }
                if let Some(error) = &self.server.last_error {
                    line(buf, "Last error", error, error);
                }
                if let Some(version) = &self.server.version {
                    line(buf, "Version", version, base);
                }
                if let Some(pid) = &self.server.pid {
                    line(buf, "PID", &pid.to_string(), base);
                }
                if let Some(address) = &self.server.address {
                    line(buf, "Address", address, base);
                }
            }
            Panel::Ui => {
                let status = self.runtime();
                line(buf, "Status", status_word(status), base);
                let delays: Vec<f64> = self.frontendSamples.iter().map(|sample| sample.delay).collect();
                line(buf, "Loop", &stat_line(&delays, 1, " ms"), base);
                let cpus: Vec<f64> = self.frontendSamples.iter().map(|sample| sample.cpu).collect();
                line(buf, "CPU", &stat_line(&cpus, 1, "%"), base);
                let memory: Vec<f64> = self.frontendSamples.iter().map(|sample| sample.memory / 1024.0 / 1024.0).collect();
                line(buf, "Memory", &stat_line(&memory, 0, " MB"), base);
                line(buf, "", if self.debugOverlay { "[x] Debug overlay" } else { "[ ] Debug overlay" }, muted);
            }
            Panel::Theme => {
                line(buf, "Name", &self.themes.selected, base);
                line(buf, "Mode", &self.themes.mode, base);
                for (key, value) in &self.themes.performance {
                    line(buf, key, value, base);
                }
                if self.canSwitchMode() {
                    line(buf, "", &format!("Switch to {}", self.nextMode()), muted);
                }
            }
            Panel::Tools => {
                line(buf, "", if self.dumping { "Writing debug snapshot…" } else { "Write debug snapshot" }, muted);
                if let Some(path) = &self.dumpPath {
                    line(buf, "", path, muted);
                }
                if let Some(error) = &self.dumpError {
                    line(buf, "", error, error);
                }
                line(buf, "Render", "", base);
                line(buf, "", if self.timing { "[x] Time to first draw" } else { "[ ] Time to first draw" }, muted);
                line(buf, "", if self.turnTokens.unwrap_or(false) { "[x] Turn token usage" } else { "[ ] Turn token usage" }, muted);
                if self.turnTokens.unwrap_or(false) {
                    line(buf, "", if self.turnTokensVerbose { "[x] Turn token usage (verbose)" } else { "[ ] Turn token usage (verbose)" }, muted);
                }
                for group in &self.groups {
                    line(buf, &group.title, "", base);
                    for (key, value) in &group.entries {
                        line(buf, key, value, base);
                    }
                }
            }
        }
        let _ = SAMPLE_INTERVAL_MILLISECONDS;
    }
}

fn status_word(status: RuntimeStatus) -> &'static str {
    match status {
        RuntimeStatus::Normal => "normal",
        RuntimeStatus::Medium => "medium",
        RuntimeStatus::High => "high",
    }
}

fn opt_str(value: &Option<String>) -> String {
    match value {
        Some(value) => format!("\"{value}\""),
        None => "null".into(),
    }
}

fn opt_num(value: &Option<String>) -> String {
    match value {
        Some(value) => value.clone(),
        None => "null".into(),
    }
}

/// `ProcessStat` value cell: `--` when empty, `toFixed(decimals) + unit`.
fn stat_line(values: &[f64], decimals: usize, unit: &str) -> String {
    match values.last() {
        None => "--".into(),
        Some(value) => format!("{:.*}{}", decimals, value, unit),
    }
}

/// `cpuPercent(microseconds, milliseconds)`.
pub fn cpuPercent(microseconds: f64, milliseconds: f64) -> f64 {
    if milliseconds <= 0.0 {
        return 0.0;
    }
    (microseconds / (milliseconds * 10.0)).max(0.0)
}

/// `runtimeStatus(samples)` - high/medium thresholds over the status window.
pub fn runtimeStatus(samples: &[ProcessSample]) -> RuntimeStatus {
    let Some(latest) = samples.last().map(|sample| sample.time) else {
        return RuntimeStatus::Normal;
    };
    let delay = samples
        .iter()
        .filter(|sample| sample.time > latest - STATUS_WINDOW_MILLISECONDS)
        .map(|sample| sample.delay)
        .fold(0.0_f64, f64::max);
    if delay >= 100.0 {
        return RuntimeStatus::High;
    }
    if delay >= 20.0 {
        return RuntimeStatus::Medium;
    }
    RuntimeStatus::Normal
}

/// `statusIcon(status)` - `●`, `⦿`, `○`.
pub fn statusIcon(status: RuntimeStatus) -> &'static str {
    match status {
        RuntimeStatus::High => "●",
        RuntimeStatus::Medium => "⦿",
        RuntimeStatus::Normal => "○",
    }
}

/// `connectionIndicator(status, attempt)` - `✓` connected, `×` disconnected
/// after 3+ attempts, `↻` otherwise.
pub fn connectionIndicator(status: &str, attempt: u32) -> ConnectionIndicator {
    if status == "connected" {
        return ConnectionIndicator { state: "connected", icon: "✓" };
    }
    if status == "reconnecting" && attempt >= 3 {
        return ConnectionIndicator { state: "disconnected", icon: "×" };
    }
    ConnectionIndicator { state: "reconnecting", icon: "↻" }
}

pub struct ConnectionIndicator {
    pub state: &'static str,
    pub icon: &'static str,
}

/// `brailleGraph(values, width = 23)` - the 2x4 braille dot columns.
pub fn brailleGraph(values: &[f64], width: usize) -> String {
    let width = if width == 0 { GRAPH_WIDTH } else { width };
    let Some(first) = values.first() else {
        return String::new();
    };
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let range = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - min;
    // Left-pad with the first sample so the graph keeps its width.
    let mut points: Vec<Option<f64>> = Vec::new();
    let padding = (width * 2).saturating_sub(values.len());
    for _ in 0..padding {
        points.push(Some(*first));
    }
    points.extend(values.iter().map(|value| Some(*value)));
    let points = &points[points.len().saturating_sub(width * 2)..];

    // Dot bit order per row: [6,2,1,0] and [7,5,4,3].
    const DOTS: [[usize; 4]; 2] = [[6, 2, 1, 0], [7, 5, 4, 3]];
    let mut out = String::with_capacity(width);
    for index in 0..width {
        let mut bits = 0u32;
        for (column, sample) in [points.get(index * 2), points.get(index * 2 + 1)].iter().enumerate() {
            let Some(Some(value)) = sample else { continue };
            let height = 1 + ((if range == 0.0 { 0.0 } else { (value - min) / range }) * 3.0).round() as usize;
            for dot in DOTS[column].iter().take(height.min(4)) {
                bits |= 1 << dot;
            }
        }
        out.push(char::from_u32(0x2800 + bits).unwrap_or(' '));
    }
    out
}
