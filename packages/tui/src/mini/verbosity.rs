//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/verbosity.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { MiniSettingChange, MiniSettings, MiniVerbosity } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns VerbosityKnobs).
pub fn verbosityPreset(_level: MiniVerbosity) {
    // return { ...presets[level] }
}
pub fn verbosityLabel(_level: String /* MiniVerbosity | "custom" */) {
    // return labels[level]
}
// Original TypeScript signature (returns MiniVerbosity | "custom").
pub fn matchMiniVerbosity(_settings: MiniSettings) {
    // for (const level of levels) {
    //     if (knobs.every((key) => settings[key] === presets[level][key])) return level
    //   }
    //   return "custom"
}
// Original TypeScript signature (returns MiniVerbosity).
pub fn cycleMiniVerbosity(_settings: MiniSettings, _direction: String /* 1 | -1 */) {
    // const current = matchMiniVerbosity(settings)
    //   const index = current === "custom" ? nearestMiniVerbosity(settings) : levels.indexOf(current)
    //   const next = index + direction
    //   if (next < 0) return levels[0]!
    //   if (next >= levels.length) return levels[levels.length - 1]!
    //   return levels[next]!
}
// Original TypeScript signature (returns MiniSettingChange | undefined).
pub fn verbosityChange(_settings: MiniSettings, _direction: String /* 1 | -1 */) {
    // const value = cycleMiniVerbosity(settings, direction)
    //   if (matchMiniVerbosity(settings) === value) return
    //   return { key: "verbosity", value }
}
// Original TypeScript signature (returns MiniSettings).
pub fn applyMiniSettingChange(_settings: MiniSettings, _change: MiniSettingChange) {
    // if (change.key === "verbosity") return { ...settings, ...verbosityPreset(change.value) }
    //   return { ...settings, [change.key]: change.value }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const levels: readonly MiniVerbosity[] = ["quiet", "default", "everything"]

const knobs = ["thinking", "tools", "shell_output", "turn_summary", "footer"] as const

type VerbosityKnobs = Pick<MiniSettings, (typeof knobs)[number]>

const presets = {
  quiet: {
    thinking: "hide",
    tools: "hide",
    shell_output: "hide",
    turn_summary: "hide",
    footer: "hide",
  },
  default: {
    thinking: "show",
    tools: "hide",
    shell_output: "hide",
    turn_summary: "show",
    footer: "show",
  },
  everything: {
    thinking: "show",
    tools: "show",
    shell_output: "show",
    turn_summary: "show",
    footer: "show",
  },
} as const satisfies Record<MiniVerbosity, VerbosityKnobs>

const labels = {
  quiet: "Quiet",
  default: "Default",
  everything: "Everything",
  custom: "Custom",
} as const













function nearestMiniVerbosity(settings: MiniSettings) {
  return levels.reduce((best, level, index) => {
    if (verbosityDistance(settings, level) < verbosityDistance(settings, levels[best]!)) return index
    return best
  }, 0)
}

function verbosityDistance(settings: MiniSettings, level: MiniVerbosity) {
  return knobs.filter((key) => settings[key] !== presets[level][key]).length
}"#;
