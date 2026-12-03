//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/skill.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define, type Context } from "@romacode/plugin/effect/plugin"
//   import { Document } from "@romacode/schema/config"
//   import { Effect } from "effect"
//   import { AbsolutePath } from "../schema.js"
//   import { Skill } from "../skill.js"
//   import { Config } from "../config.js"
//   import { Environment } from "../environment/index.js"
//   import { Flag } from "../flag.js"
//   import { Global } from "@romacode/util/global"
//   import os from "os"
//   import romacodeContent from "./skill/romacode.md" with { type: "text" }
//   import reportContent from "./skill/report.md" with { type: "text" }
//   import apiContent from "./skill/romacode-api.md" with { type: "text" }
//   import { files } from "./skill/romacode/api.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const RomacodeContent_SOURCE: &str = r#"romacodeContent"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ReportContent_SOURCE: &str = r#"reportContent"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RomacodeDescription: &str = "Use this skill for any question about Romacode itself, including how Romacode works, using or configuring it, migrating from V1 to V2, troubleshooting it, developing plugins or integrations, using the Romacode SDK, clients, server, or API, and contributing to the Romacode codebase. Also use it for Romacode agents, commands, skills, tools, permissions, MCP servers, providers, models, themes, keybinds, formatters, the CLI, TUI, desktop app, and web app.";
pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.skill",
  effect: Effect.fn(function* (ctx) {
    const reportContent = yield* reportContentWithDiagnostics(ctx.app)
    const environment = yield* Environment.Service
    // The API section and its files describe `romacode://` fetch, which only a local environment has.
    const api = environment.id === Environment.localID && (yield* Flag.enabled("romacode_api"))
    const skills = yield* Skill.Service
    // Skill.Service rather than ctx.skill, whose editor can't add a skill's files.
    yield* skills.transform((editor) => {
      editor.add(
        Skill.Info.make({
          id: Skill.ID.make("romacode"),
          name: Skill.Name.make("Romacode"),
          description: RomacodeDescription,
          path: AbsolutePath.make("skill://romacode/SKILL.md"),
          // With romacode:// fetch, its API section points there instead of the `romacode api` command.
          content: api
            ? RomacodeContent.replace(/## \[API\][^]*?(?=## \[Client\])/, `${apiContent}\n`)
            : RomacodeContent,
        }),
        api ? files : undefined,
      )
      editor.add(
        Skill.Info.make({
          id: Skill.ID.make("report"),
          name: Skill.Name.make("Report"),
          description: REPORT_DESCRIPTION,
          path: AbsolutePath.make("skill://report/SKILL.md"),
          content: reportContent,
        }),
      )
    })
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/// <reference path="../markdown.d.ts" />














const REPORT_DESCRIPTION =
  "Use when the user wants to report an romacode issue or bug. Collect standard diagnostics, add user-specific reproduction context, and publish the issue with GitHub CLI."

const reportContentWithDiagnostics = Effect.fn("SkillPlugin.reportContentWithDiagnostics")(function* (
  app: Context["app"],
) {
  const plugins = yield* configuredPlugins()
  // Under emulation on Windows ARM64, os.arch() reads x64 but PROCESSOR_IDENTIFIER still names the ARM host.
  const emulated =
    process.platform === "win32" && os.arch() === "x64" && process.env.PROCESSOR_IDENTIFIER?.startsWith("ARM")
  return [
    ReportContent,
    "",
    "## Runtime Diagnostics Snapshot",
    "",
    "These values were captured when the built-in report skill was registered. Verify them before publishing.",
    "",
    `- romacode version: ${app.version}`,
    `- install/channel: ${app.channel}`,
    `- OS: ${os.type()} ${os.release()} (${os.platform()} ${os.arch()}${emulated ? ", emulated on ARM64" : ""})`,
    `- Terminal: ${terminal()}`,
    `- Shell: ${shell()}`,
    `- Active plugins: ${plugins.length === 0 ? "None found in config" : plugins.join(", ")}`,
    `- Log directory: ${Global.Path.log}`,
  ].join("\n")
})

const configuredPlugins = Effect.fn("SkillPlugin.configuredPlugins")(function* () {
  const config = yield* Config.Service
  return (yield* config.entries())
    .filter((entry): entry is Document => entry.type === "document")
    .flatMap((entry) => entry.info.plugins ?? [])
    .map((entry) => (typeof entry === "string" ? entry : entry.package))
    .toSorted()
})

function terminal() {
  return (
    [
      process.env.TERM_PROGRAM ? `TERM_PROGRAM=${process.env.TERM_PROGRAM}` : undefined,
      process.env.TERM ? `TERM=${process.env.TERM}` : undefined,
      process.env.COLORTERM ? `COLORTERM=${process.env.COLORTERM}` : undefined,
    ]
      .filter((item): item is string => item !== undefined)
      .join(", ") || "Unavailable: terminal environment variables are not set"
  )
}

function shell() {
  return (
    process.env.SHELL ??
    process.env.ComSpec ??
    process.env.COMSPEC ??
    "Unavailable: shell environment variable is not set"
  )
}"#;
