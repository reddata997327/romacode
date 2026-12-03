//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/attention.ts`.
//!
//! Cross-platform attention: system notification + sound triggering, gated on
//! terminal focus state and the attention settings. The renderer boundary
//! becomes a trait; the notify state machine is ported 1:1.
//!
// Original imports (mapped to crate modules):
//   /// <reference path="./audio.d.ts" />
//   import type { Attention, AttentionNotifyOptions, AttentionNotifyResult, AttentionNotifySkipReason, AttentionWhen, AttentionSoundName } from "@romacode/plugin/tui/context"
//   import { Config } from "./config"
//   import { Schema } from "effect"
//   import stripAnsi from "strip-ansi"
//   import * as TuiAudio from "./audio"
//   import { defaultSoundPath, questionSoundPath, warningSoundPath, errorSoundPath, subagentDoneSoundPath } from "#attention-sounds"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::audio::{self, AudioPlayOptions, AudioSound};

pub const DEFAULT_TITLE: &str = "Romacode";
pub const TITLE_LIMIT: usize = 80;
pub const MESSAGE_LIMIT: usize = 240;

/// `AttentionSoundName` (audio event categories).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttentionSoundName {
    Default,
    Question,
    Error,
    Done,
    SubagentDone,
}

impl AttentionSoundName {
    pub fn as_str(self) -> &'static str {
        match self {
            AttentionSoundName::Default => "default",
            AttentionSoundName::Question => "question",
            AttentionSoundName::Error => "error",
            AttentionSoundName::Done => "done",
            AttentionSoundName::SubagentDone => "subagent_done",
        }
    }

    /// `Schema.is(Config.AttentionSoundName)` equivalent.
    pub fn parse(value: &str) -> Option<AttentionSoundName> {
        match value {
            "default" => Some(AttentionSoundName::Default),
            "question" => Some(AttentionSoundName::Question),
            "error" => Some(AttentionSoundName::Error),
            "done" => Some(AttentionSoundName::Done),
            "subagent_done" => Some(AttentionSoundName::SubagentDone),
            _ => None,
        }
    }
}

/// Built-in sound files, keyed by event. The `#attention-sounds` module
/// resolves the pack directory (`@romacode/ui/audio/<name>`); the file names
/// are preserved here.
fn builtin_sounds(name: AttentionSoundName) -> &'static str {
    match name {
        AttentionSoundName::Default => "bip-bop-01.mp3",
        AttentionSoundName::Question => "bip-bop-03.mp3",
        AttentionSoundName::Error => "nope-03.mp3",
        AttentionSoundName::Done => "bip-bop-01.mp3",
        AttentionSoundName::SubagentDone => "yup-01.mp3",
    }
}

/// `AttentionWhen` - when a notification or sound may fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttentionWhen {
    Always,
    Blurred,
    Focused,
}

/// `AttentionNotifySkipReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttentionNotifySkipReason {
    AttentionDisabled,
    RendererDestroyed,
    EmptyMessage,
    FocusUnknown,
    Focused,
    Blurred,
}

impl AttentionNotifySkipReason {
    pub fn as_str(self) -> &'static str {
        match self {
            AttentionNotifySkipReason::AttentionDisabled => "attention_disabled",
            AttentionNotifySkipReason::RendererDestroyed => "renderer_destroyed",
            AttentionNotifySkipReason::EmptyMessage => "empty_message",
            AttentionNotifySkipReason::FocusUnknown => "focus_unknown",
            AttentionNotifySkipReason::Focused => "focused",
            AttentionNotifySkipReason::Blurred => "blurred",
        }
    }
}

/// `AttentionNotifyResult`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttentionNotifyResult {
    pub ok: bool,
    pub notification: bool,
    pub sound: bool,
    pub skipped: Option<AttentionNotifySkipReason>,
}

fn skipped(reason: AttentionNotifySkipReason) -> AttentionNotifyResult {
    AttentionNotifyResult { ok: false, notification: false, sound: false, skipped: Some(reason) }
}

/// Notification/sound request (`AttentionNotifyOptions`).
#[derive(Debug, Clone, Default)]
pub struct AttentionNotifyOptions {
    pub title: Option<String>,
    pub message: String,
    /// `false` disables the notification entirely; `{ when }` scopes it.
    pub notification: Option<AttentionWhen>,
    pub notification_disabled: bool,
    /// `false` disables sound; `{ name, when, volume }` scopes it.
    pub sound: Option<AttentionWhen>,
    pub sound_disabled: bool,
    pub sound_name: Option<String>,
    pub sound_volume: Option<f64>,
}

/// The attention settings slice (`Pick<Config.Resolved, "attention">`).
#[derive(Debug, Clone)]
pub struct AttentionSettings {
    pub notifications: bool,
    pub sound: bool,
    pub volume: f64,
    /// Per-event sound file overrides.
    pub sounds: std::collections::BTreeMap<String, String>,
}

impl Default for AttentionSettings {
    fn default() -> AttentionSettings {
        AttentionSettings {
            notifications: false,
            sound: false,
            volume: 0.4,
            sounds: std::collections::BTreeMap::new(),
        }
    }
}

/// `FocusState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusState {
    Unknown,
    Focused,
    Blurred,
}

/// The renderer boundary: focus events plus the desktop notification trigger.
pub trait AttentionRenderer {
    fn is_destroyed(&self) -> bool;
    fn set_focus_listener(&mut self, focused: bool);
    fn triggerNotification(&mut self, message: &str, title: &str) -> bool;
}

/// `AttentionHost` - the object returned by `createTuiAttention`.
pub struct AttentionHost {
    focus: FocusState,
    disposed: bool,
}

impl AttentionHost {
    /// `notify(request)` - the full decision tree of the original.
    pub fn notify(
        &mut self,
        renderer: &mut dyn AttentionRenderer,
        config: &AttentionSettings,
        request: &AttentionNotifyOptions,
    ) -> AttentionNotifyResult {
        if !config.notifications && !config.sound {
            return skipped(AttentionNotifySkipReason::AttentionDisabled);
        }
        if self.disposed || renderer.is_destroyed() {
            return skipped(AttentionNotifySkipReason::RendererDestroyed);
        }

        let message = normalizeText(Some(request.message.as_str()), "", MESSAGE_LIMIT);
        if message.is_empty() {
            return skipped(AttentionNotifySkipReason::EmptyMessage);
        }

        let notification_when = request.notification.unwrap_or(AttentionWhen::Blurred);
        let notification_skip = focusSkip(notification_when, self.focus);
        let notification_requested = config.notifications && !request.notification_disabled;
        let should_notify = notification_requested && notification_skip.is_none();
        let notification = if should_notify {
            renderer.triggerNotification(&message, &normalizeText(request.title.as_deref(), DEFAULT_TITLE, TITLE_LIMIT))
        } else {
            false
        };

        let volume = soundVolume(request, config);
        let sound_when = request.sound.unwrap_or(AttentionWhen::Always);
        let sound_skip = if volume.is_some() { focusSkip(sound_when, self.focus) } else { None };
        let sound_name = request
            .sound_name
            .as_deref()
            .and_then(AttentionSoundName::parse)
            .unwrap_or(AttentionSoundName::Default);
        let sound = match (volume, sound_skip) {
            (Some(volume), None) => self.playSound(config, sound_name, volume as f32),
            _ => false,
        };

        if !notification && !sound {
            if notification_requested {
                if let Some(reason) = notification_skip {
                    return skipped(reason);
                }
            }
            if let Some(reason) = sound_skip {
                return skipped(reason);
            }
        }

        AttentionNotifyResult { ok: notification || sound, notification, sound, skipped: None }
    }

    /// `playSound(name, volume)` - config override first, built-in second,
    /// first successful playback wins.
    fn playSound(&mut self, config: &AttentionSettings, name: AttentionSoundName, volume: f32) -> bool {
        let mut files: Vec<String> = Vec::new();
        if let Some(path) = config.sounds.get(name.as_str()) {
            files.push(path.clone());
        }
        files.push(builtin_sounds(name).to_string());

        for file in files {
            let Some(current) = audio::loadSoundFile(&file) else {
                continue;
            };
            if self.disposed {
                return false;
            }
            if audio::play(&current, Some(AudioPlayOptions { volume: Some(volume) })).is_some() {
                return true;
            }
        }
        false
    }

    /// `dispose()` - detaches the focus listeners.
    pub fn dispose(&mut self, renderer: &mut dyn AttentionRenderer) {
        if self.disposed {
            return;
        }
        self.disposed = true;
        renderer.set_focus_listener(false);
    }
}

/// `createTuiAttention({ renderer, config, audio? })` - wires focus listeners
/// and returns the host.
pub fn createTuiAttention(renderer: &mut dyn AttentionRenderer) -> AttentionHost {
    renderer.set_focus_listener(true);
    AttentionHost { focus: FocusState::Unknown, disposed: false }
}

impl AttentionHost {
    /// Focus event from the renderer.
    pub fn set_focus(&mut self, focus: FocusState) {
        self.focus = focus;
    }
}

/// `normalizeText(input, fallback, limit)` - strips ANSI, collapses
/// whitespace, removes control characters, truncates by code points.
pub fn normalizeText(input: Option<&str>, fallback: &str, limit: usize) -> String {
    let stripped = strip_ansi(input.unwrap_or(""));
    let collapsed = collapse_whitespace(&stripped);
    let cleaned = remove_control_chars(&collapsed);
    let trimmed = cleaned.trim();
    let normalized = if trimmed.is_empty() { fallback.to_string() } else { trimmed.to_string() };
    normalized.chars().take(limit).collect()
}

/// `stripAnsi` - removes CSI/OSC escape sequences.
pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                // CSI: swallow until a byte in @-~ terminates the sequence.
                for c in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&c) {
                        break;
                    }
                }
                continue;
            }
            if chars.peek() == Some(&']') {
                chars.next();
                // OSC: swallow until BEL or ST.
                let mut previous = ' ';
                for c in chars.by_ref() {
                    if c == '\u{7}' || (previous == '\u{1b}' && c == '\\') {
                        break;
                    }
                    previous = c;
                }
                continue;
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// `[ \t]*[\r\n]+[ \t]*` -> single space.
fn collapse_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pending_break = false;
    for c in input.chars() {
        if c == '\r' || c == '\n' {
            pending_break = true;
            continue;
        }
        if pending_break {
            if !(c == ' ' || c == '\t') {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                pending_break = false;
            }
            if c == ' ' || c == '\t' {
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Removes `[\u0000-\u0009\u000B\u000C\u000E-\u001F\u007F-\u009F]`.
fn remove_control_chars(input: &str) -> String {
    input
        .chars()
        .filter(|c| {
            let code = *c as u32;
            !(code <= 0x09 || code == 0x0B || code == 0x0C || (0x0E..=0x1F).contains(&code) || (0x7F..=0x9F).contains(&code))
        })
        .collect()
}

/// `clampVolume(volume)`.
pub fn clampVolume(volume: f64) -> f64 {
    if !volume.is_finite() {
        return 0.0;
    }
    volume.clamp(0.0, 1.0)
}

/// `soundVolume(input, config)` - `None` means "no sound".
fn soundVolume(input: &AttentionNotifyOptions, config: &AttentionSettings) -> Option<f64> {
    if !config.sound {
        return None;
    }
    if input.sound_disabled {
        return None;
    }
    if input.sound.is_none() {
        return Some(clampVolume(config.volume));
    }
    Some(clampVolume(input.sound_volume.unwrap_or(config.volume)))
}

/// `focusSkip(when, focus)`.
fn focusSkip(when: AttentionWhen, focus: FocusState) -> Option<AttentionNotifySkipReason> {
    if when == AttentionWhen::Always {
        return None;
    }
    if focus == FocusState::Unknown {
        return Some(AttentionNotifySkipReason::FocusUnknown);
    }
    if when == AttentionWhen::Blurred && focus == FocusState::Focused {
        return Some(AttentionNotifySkipReason::Focused);
    }
    if when == AttentionWhen::Focused && focus == FocusState::Blurred {
        return Some(AttentionNotifySkipReason::Blurred);
    }
    None
}

// `AudioSound` re-export keeps callers free of the audio module import.
pub type Sound = AudioSound;
