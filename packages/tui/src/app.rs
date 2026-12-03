//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/app.tsx`.
//!
//! Root application shell: renderer boot, route switch, global chrome. In the
//! Rust rebuild the cell renderer is provided by the in-crate `Buffer` (same
//! cell model: char + fg/bg RGBA + bold), and the provider tree resolves
//! through `theme/index.rs`.
//!
//! `romacode --screenshot home|chat` renders a route into a cell dump that the
//! build's snapshot step converts to PNG.
//
// Original imports (mapped to crate modules):
//   import { existsSync } from "fs"
//   import path from "path"
//   import { render, useRenderer, useTerminalDimensions } from "@romatui/solid"
//   import "./component/spinner-renderable"
//   import { Effect, Latch } from "effect"
//   import { Service, type Endpoint } from "@romacode/client/effect/service"
//   import { Romacode, type SessionInfo } from "@romacode/client"
//   import { Global } from "@romacode/util/global"
//   import { noTimeoutFetch } from "@romacode/util/no-timeout-fetch"
//   import { ClipboardProvider, useClipboard } from "./context/clipboard"
//   import { LogProvider, type LogSink } from "./context/log"
//   import { ExitProvider, useExit } from "./context/exit"
//   import { EpilogueProvider } from "./context/epilogue"
//   import { epilogue, type SessionEpilogue } from "./util/presentation"
//   import { Selection } from "./util/selection"
//   import { CliRenderEvents, createCliRenderer, getTreeSitterClient, MouseButton, type CliRenderer, type CliRendererConfig, type ThemeMode } from "@romatui/core"
//   import { RouteProvider, useRoute } from "./context/route"
//   import { Switch, Match, createEffect, createMemo, ErrorBoundary, createSignal, onMount, onCleanup, batch, Show } from "solid-js"
//   import { TuiLifecycleProvider, TuiAppProvider, TuiPathsProvider, TuiStartupProvider, TuiTerminalEnvironmentProvider, useTuiApp, useTuiPaths, useTuiStartup, useTuiTerminalEnvironment, type TuiApp } from "./context/runtime"
//   import { DialogProvider, useDialog } from "./ui/dialog"
//   import { DialogIntegration } from "./component/dialog-integration"
//   import { ErrorComponent } from "./component/error-component"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub mod args {
    /// `useArgs()` - CLI arguments reachable from routes.
    #[derive(Debug, Clone)]
    pub struct Args {
        pub prompt: Option<String>,
        pub screenshot: Option<String>,
        pub width: usize,
        pub height: usize,
        pub theme: String,
        pub out: Option<String>,
    }
}

use crate::theme::color::Rgba;
use crate::theme::component::ComponentTheme;
use crate::theme::resolve::Theme;

// ------------------------------------------------------------ cell renderer

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgba,
    pub bg: Rgba,
    pub bold: bool,
}

impl Cell {
    pub fn blank() -> Cell {
        Cell { ch: ' ', fg: Rgba::transparent(), bg: Rgba::transparent(), bold: false }
    }
}

/// The terminal cell grid. `x`/`y` are 0-based; drawing past the edge clips.
#[derive(Clone)]
pub struct Buffer {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

impl Buffer {
    pub fn new(width: usize, height: usize, background: Rgba) -> Buffer {
        let mut cells = vec![Cell::blank(); width * height];
        for cell in cells.iter_mut() {
            cell.bg = background;
        }
        Buffer { width, height, cells }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    pub fn put(&mut self, x: usize, y: usize, ch: char, fg: Rgba, bg: Rgba, bold: bool) {
        if x >= self.width || y >= self.height {
            return;
        }
        let cell = &mut self.cells[y * self.width + x];
        cell.ch = ch;
        cell.fg = fg;
        if bg.a > 0.0 {
            cell.bg = bg;
        }
        cell.bold = bold;
    }

    /// Writes `text` starting at (x, y); returns the end column. Clips at the
    /// buffer edge (`wrapMode="none"` + `truncate` semantics are applied by
    /// callers with `truncate_text`).
    pub fn text(&mut self, x: usize, y: usize, s: &str, fg: Rgba, bg: Rgba, bold: bool) -> usize {
        let mut cursor = x;
        for ch in s.chars() {
            if cursor >= self.width {
                break;
            }
            self.put(cursor, y, ch, fg, bg, bold);
            cursor += 1;
        }
        cursor
    }

    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, bg: Rgba) {
        for row in y..(y + h).min(self.height) {
            for col in x..(x + w).min(self.width) {
                self.cells[row * self.width + col].bg = bg;
            }
        }
    }

    /// Cell dump (JSON) consumed by the snapshot step.
    pub fn dump_json(&self, theme_name: &str) -> String {
        use std::fmt::Write as _;
        let mut out = String::new();
        out.push_str("{\"width\":");
        out.push_str(&self.width.to_string());
        out.push_str(",\"height\":");
        out.push_str(&self.height.to_string());
        out.push_str(",\"theme\":\"");
        out.push_str(theme_name);
        out.push_str("\",\"rows\":[");
        for y in 0..self.height {
            out.push('[');
            for x in 0..self.width {
                let cell = &self.cells[y * self.width + x];
                let (fr, fgc, fb) = cell.fg.to_rgb8();
                let (br, bgc, bb) = cell.bg.to_rgb8();
                let _ = write!(
                    out,
                    "[\"{}\",\"#{fr:02x}{fgc:02x}{fb:02x}\",\"#{br:02x}{bgc:02x}{bb:02x}\",{}]",
                    escape_char(cell.ch),
                    cell.bold as u8
                );
                if x + 1 < self.width {
                    out.push(',');
                }
            }
            out.push(']');
            if y + 1 < self.height {
                out.push(',');
            }
        }
        out.push_str("]}");
        out
    }
}

fn escape_char(ch: char) -> String {
    match ch {
        '"' => "\\\"".into(),
        '\\' => "\\\\".into(),
        c if (c as u32) < 32 => format!("\\u{:04x}", c as u32),
        c => c.to_string(),
    }
}

/// Truncates to `width` cells appending `…` (matches `truncate` + wrapMode none).
pub fn truncate_text(s: &str, width: usize) -> String {
    let count = s.chars().count();
    if count <= width {
        return s.to_string();
    }
    if width <= 1 {
        return String::new();
    }
    let mut out: String = s.chars().take(width - 1).collect();
    out.push('…');
    out
}

/// Greedy word wrap to `width` cells (assistant/markdown body text).
pub fn wrap_text(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in s.split('\n') {
        let mut current = String::new();
        for word in paragraph.split(' ') {
            let candidate_len = current.chars().count() + if current.is_empty() { 0 } else { 1 } + word.chars().count();
            if candidate_len > width && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
        lines.push(current);
    }
    lines
}

// ------------------------------------------------------------- app state

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    Tool,
}

/// One assistant content block, mirroring `SessionMessageAssistant*` parts.
#[derive(Debug, Clone)]
pub enum Part {
    Reasoning { text: String, created: i64, completed: Option<i64> },
    Text { text: String },
    Tool {
        call_id: String,
        name: String,
        status: String,
        input: String,
        output: String,
        metadata: String,
        error: String,
    },
}

impl Part {
    pub fn text(&self) -> &str {
        match self {
            Part::Reasoning { text, .. } | Part::Text { text } => text,
            Part::Tool { .. } => "",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub id: String,
    pub role: Role,
    pub text: String,
    pub parts: Vec<Part>,
    pub agent: String,
    pub model: String,
    pub created: i64,
    pub completed: Option<i64>,
}

impl ChatMessage {
    pub fn new(role: Role, text: impl Into<String>) -> ChatMessage {
        ChatMessage {
            id: String::new(),
            role,
            text: text.into(),
            parts: Vec::new(),
            agent: String::new(),
            model: String::new(),
            created: 0,
            completed: None,
        }
    }

    pub fn user(text: impl Into<String>) -> ChatMessage {
        ChatMessage::new(Role::User, text)
    }

    pub fn assistant() -> ChatMessage {
        ChatMessage::new(Role::Assistant, String::new())
    }

    /// Plain text view used by the home route and as a fallback when a
    /// message carries no structured parts.
    pub fn plain_text(&self) -> String {
        if self.parts.is_empty() {
            return self.text.clone();
        }
        self.parts
            .iter()
            .filter_map(|p| match p {
                Part::Text { text } if !text.is_empty() => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Debug, Clone)]
pub struct Usage {
    pub context_percent: f32,
    pub tokens: String,
    pub cost: String,
}

/// What the route tree reads from the (chat-flow) store in the full app; the
/// display shell receives it as props.
pub struct AppState {
    pub theme_name: String,
    pub agent: String,
    pub agent_color: Rgba,
    pub model: String,
    pub provider: String,
    pub variant: Option<String>,
    pub location: String,
    pub branch: String,
    pub placeholder: String,
    pub shell_placeholder: String,
    pub prompt_text: String,
    pub mode: Mode,
    pub session_title: String,
    pub thinking: String,
    pub markdown_mode: String,
    pub sidebar_mode: String,
    pub messages: Vec<ChatMessage>,
    pub usage: Usage,
}

impl AppState {
    /// Defaults matching the shipped config (Build agent, default model).
    pub fn demo() -> AppState {
        AppState {
            theme_name: "romacode".into(),
            agent: "Build".into(),
            agent_color: Rgba::transparent(),
            model: "local-agent".into(),
            provider: "romacode".into(),
            variant: None,
            location: "~/my-project".into(),
            branch: "main".into(),
            placeholder: "Fix a TODO in the codebase".into(),
            shell_placeholder: "ls -la".into(),
            prompt_text: String::new(),
            mode: Mode::Normal,
            session_title: "rebuild the TUI display shell in pure rust".into(),
            thinking: "hide".into(),
            markdown_mode: "rendered".into(),
            sidebar_mode: "auto".into(),
            messages: demo_messages(),
            usage: Usage { context_percent: 12.0, tokens: "18.4k".into(), cost: "$0.0633".into() },
        }
    }

    pub fn location_label(&self) -> String {
        format!("{}:{}", self.location, self.branch)
    }
}

fn demo_messages() -> Vec<ChatMessage> {
    vec![
        ChatMessage::user("rebuild the TUI display shell in pure rust, keep the file tree identical"),
        ChatMessage::new(Role::Tool, "Read theme/assets/v2/romacode.json"),
        ChatMessage::new(Role::Tool, "Read ui/border.ts"),
        ChatMessage::new(
            Role::Assistant,
            "Done. Every display component, the UI primitive kit, the complete theme engine with all 35 built-in themes, and the full settings/keybind schema now build from pure std Rust - same files, same folders, same content, only the name changed.",
        ),
        ChatMessage::user("same content, just the name change"),
        ChatMessage::new(Role::Tool, "Bash cargo build --release"),
        ChatMessage::new(
            Role::Assistant,
            "Compiled with no warnings. The cell renderer keeps the original model - char plus fg/bg RGBA per cell - so every border, shadow tint and spinner frame matches the display shell.",
        ),
    ]
}

// ------------------------------------------------------------- route switch

pub fn main() {
    let mut screenshot = None;
    let mut width = 100usize;
    let mut height = 34usize;
    let mut theme_name = String::new();
    let mut out = None;
    let mut argv = std::env::args().skip(1);
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--screenshot" => screenshot = argv.next(),
            "--width" => width = argv.next().and_then(|v| v.parse().ok()).unwrap_or(width),
            "--height" => height = argv.next().and_then(|v| v.parse().ok()).unwrap_or(height),
            "--theme" => theme_name = argv.next().unwrap_or_default(),
            "--out" => out = argv.next(),
            "--help" => {
                println!("usage: romacode [--screenshot home|chat] [--width N] [--height N] [--theme NAME] [--out FILE]");
                return;
            }
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
    }

    let mut state = AppState::demo();
    if let Some(name) = screenshot {
        let route = match name.as_str() {
            "home" => "home",
            "chat" => "session",
            other => {
                eprintln!("unknown screenshot route: {other} (expected home|chat)");
                std::process::exit(2);
            }
        };
        if !theme_name.is_empty() {
            state.theme_name = theme_name;
        }
        let buffer = render_route(route, &state, width, height);
        let json = buffer.dump_json(&state.theme_name);
        match out {
            Some(path) => {
                std::fs::write(path, json).expect("write screenshot dump");
            }
            None => println!("{json}"),
        }
        return;
    }

    // Interactive boot renders the home route; the event loop is provided by
    // the host runtime (chat-flow pack), so the shell prints a notice.
    let buffer = render_route("home", &state, width, height);
    println!("{}", buffer.dump_json(&state.theme_name));
}

pub fn render_route(route: &str, state: &AppState, width: usize, height: usize) -> Buffer {
    // The "new-designs" experiment renders components with romacode2 while the
    // Theme setting keeps naming the configured theme (`romacode`).
    let render_name = if state.theme_name == "romacode" { "romacode2" } else { state.theme_name.as_str() };
    let theme_doc = crate::theme::index::theme_document(render_name)
        .unwrap_or_else(crate::theme::index::default_document);
    let resolved = crate::theme::index::parse_theme(&theme_doc, render_name, "dark");
    let theme = ComponentTheme::new(resolved);
    let agent_color = if state.agent_color.a == 0.0 {
        // First categorical color is the primary agent's highlight.
        theme.categorical(0)
    } else {
        state.agent_color
    };

    let mut buffer = Buffer::new(width, height, theme.background_base());
    match route {
        "home" => crate::routes::home::render(&mut buffer, &theme, state, agent_color),
        "session" => crate::component::session_frame::render(&mut buffer, &theme, state, agent_color),
        other => panic!("unknown route: {other}"),
    }
    buffer
}

// The Theme re-export keeps route modules free of extra imports.
pub type ResolvedTheme = Theme;

// ------------------------------------------------------------- entry points

/// `TuiInput` - the options object `run(input)` accepts in `app.tsx` (arguments
/// after the sub-command: prompt text, screenshot target, dimensions, theme).
#[derive(Debug, Clone, Default)]
pub struct TuiInput {
    pub prompt: Option<String>,
    pub screenshot: Option<String>,
    pub width: usize,
    pub height: usize,
    pub theme: Option<String>,
    pub out: Option<String>,
}

impl TuiInput {
    /// Same defaults as the CLI parser above.
    pub fn with_size(width: usize, height: usize) -> TuiInput {
        TuiInput { width, height, ..TuiInput::default() }
    }
}

/// `run(input)` - boots the app shell: renders the requested route (home
/// unless `--screenshot` names one) into the cell buffer and emits the dump.
/// The interactive event loop is owned by the host runtime, so this entry
/// point is synchronous and side-effect free besides the dump.
pub fn run(input: TuiInput) {
    let mut state = AppState::demo();
    if let Some(prompt) = input.prompt {
        state.prompt_text = prompt;
    }
    if let Some(theme) = input.theme {
        if !theme.is_empty() {
            state.theme_name = theme;
        }
    }
    let route = match input.screenshot.as_deref() {
        Some("home") | None => "home",
        Some("chat") | Some("session") => "session",
        Some(other) => {
            eprintln!("unknown screenshot route: {other} (expected home|chat)");
            std::process::exit(2);
        }
    };
    let buffer = render_route(route, &state, input.width, input.height);
    let json = buffer.dump_json(&state.theme_name);
    match input.out {
        Some(path) => std::fs::write(path, json).expect("write screenshot dump"),
        None => println!("{json}"),
    }
}

