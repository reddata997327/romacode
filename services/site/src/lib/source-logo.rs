//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/source-logo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { installs, sdkInstalls } from "./install-commands"
//   import { forHumansRows } from "./source-logo-nav"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sourceLogo: &str = "<!--\n\n                                                                    ██\n  ▓▓▓▓▓▓▓▓  ▓▓▓▓▓▓▓▓  ▓▓▓▓▓▓▓▓  ▓▓▓▓▓▓    ████████  ████████  ████████░░████████\n  ▓▓░░░░▓▓░░▓▓░░░░▓▓░░▓▓░░░░▓▓░░▓▓░░░░▓▓  ██░░░░░░░░██░░░░██░░██░░░░██░░██░░░░██░░\n  ▓▓░░  ▓▓░░▓▓░░  ▓▓░░▓▓▓▓▓▓▓▓░░▓▓░░  ▓▓░░██░░      ██░░  ██░░██░░  ██░░████████░░\n  ▓▓░░  ▓▓░░▓▓░░  ▓▓░░▓▓░░░░░░░░▓▓░░  ▓▓░░██░░      ██░░  ██░░██░░  ██░░██░░░░░░░░\n  ▓▓▓▓▓▓▓▓░░▓▓▓▓▓▓▓▓░░▓▓▓▓▓▓▓▓  ▓▓░░  ▓▓░░████████  ████████░░████████░░████████\n    ░░░░░░░░▓▓░░░░░░░░  ░░░░░░░░  ░░    ░░  ░░░░░░░░  ░░░░░░░░  ░░░░░░░░  ░░░░░░░░\n              ░░\n\n  The open source coding agent\n  A product of Anomaly\n  ${buildStamp}\n\n  FOR HUMANS\n${forHumans}\n\n  FOR AGENTS\n  ├── Index          /llms.txt\n  ├── Full text      /llms-full.txt\n  ├── Markdown       add .md to any page, or send Accept: text/markdown\n  ├── Sitemap        /sitemap.xml\n  ├── Releases       /changelog.xml (RSS), /changelog.json (JSON)\n  └── Server API     /openapi.json\n\n  INSTALL\n${installRows}\n\n  DEVTOOLS\n  ├── Open           Cmd+Opt+J or Ctrl+Shift+J in Chrome\n  ├── Run            romacode.help() in the DevTools console\n  └── Try            romacode.try() for Romacode Lite, nothing to install\n\n  BUGS\n  ├── Report         github.com/reddata997327/romacode/issues/new\n  ├── Include        what you saw, the steps, your OS and terminal\n  ├── Version        romacode -v\n  ├── Logs           romacode debug paths log\n  └── Security       /.well-known/security.txt for vulnerabilities\n\n-->";

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The comment at the top of every page's source: the wordmark with a drop shadow (▓ open, █ code,
// ░ shadow), then pointers for people and agents, each section's rows on a ├── / └── tree under its
// title. Concept 1 "Manifest", option 13, list style 2, from
// /Users/davidhill/.local/share/romacode/worktree/012780/source-concepts. It must not contain "--".
// The build line under the tagline, from src/lib/build-stamp.json (script/build-stamp.ts, run by the
// build and dev scripts). A glob, so a checkout that never ran the script still renders. FOR HUMANS
// starts with the main nav, from the nav data (source-logo-nav.ts), so it follows the header.
const forHumans = forHumansRows()

// INSTALL lists the site's install commands and the SDK's. Bun's needs --trust, which an HTML
// comment can't hold, so it is left out here.
const installRows = [
  ...installs.filter((item) => !item.command.includes("--")),
  { name: "SDK", command: sdkInstalls[0].command },
]
  .map((item, index, rows) => `  ${index === rows.length - 1 ? "└──" : "├──"} ${item.name.padEnd(15)}${item.command}`)
  .join("\n")

const stamp = Object.values(
  import.meta.glob<{ default: { version: string; commit: string; date: string } }>("./build-stamp.json", {
    eager: true,
  }),
)[0]?.default
const buildStamp = stamp
  ? `v${stamp.version} · ${stamp.commit} · ${stamp.date === "dev" ? "dev" : `built ${stamp.date}`}`
  : "dev""#;
