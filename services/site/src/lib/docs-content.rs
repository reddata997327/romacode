//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/docs-content.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { config } from "~/config"
//   import { docsUrl, v1DocsUrl } from "~/lib/docs"
//   import { docsInstalls } from "~/lib/install-commands"
//   import { blocks, codeFence, link, richToMarkdown, type RichText } from "~/lib/markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const docsProducts_SOURCE: &str = r#"[
  { label: "Docs", href: docsUrl() },
  { label: "CLI", href: docsUrl("/cli") },
  { label: "Build", href: docsUrl("/build") },
  { label: "API", href: docsUrl("/api") },
  { label: "Console", href: docsUrl("/console") },
  { label: "V1", href: v1DocsUrl() },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const docsPages_SOURCE: &str = r#"[
  { label: "Intro", href: docsUrl() },
  { label: "Config", href: docsUrl("/config") },
  { label: "V1 migration", href: docsUrl("/migrate-v1") },
  { label: "Troubleshoot", href: docsUrl("/troubleshooting") },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const docsConfigure_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DownloadGroup = String /* { platform: string */; // original: type DownloadGroup = { platform: string
pub const cliDownloads_SOURCE: &str = r#"[
  {
    platform: "macOS",
    links: [
      ["Apple silicon", `${update}/cli/romacode/romacode-darwin-arm64.zip`],
      ["Intel", `${update}/cli/romacode/romacode-darwin-x64.zip`],
      ["Intel (baseline)", `${update}/cli/romacode/romacode-darwin-x64-baseline.zip`],
    ],
  },
  {
    platform: "Windows",
    links: [
      ["ARM64", `${update}/cli/romacode/romacode-windows-arm64.zip`],
      ["x64", `${update}/cli/romacode/romacode-windows-x64.zip`],
      ["x64 (baseline)", `${update}/cli/romacode/romacode-windows-x64-baseline.zip`],
    ],
  },
  {
    platform: "Linux (glibc)",
    links: [
      ["ARM64", `${update}/cli/romacode/romacode-linux-arm64.tar.gz`],
      ["x64", `${update}/cli/romacode/romacode-linux-x64.tar.gz`],
      ["x64 (baseline)", `${update}/cli/romacode/romacode-linux-x64-baseline.tar.gz`],
    ],
  },
  {
    platform: "Linux (musl)",
    links: [
      ["ARM64", `${update}/cli/romacode/romacode-linux-arm64-musl.tar.gz`],
      ["x64", `${update}/cli/romacode/romacode-linux-x64-musl.tar.gz`],
      ["x64 (baseline)", `${update}/cli/romacode/romacode-linux-x64-baseline-musl.tar.gz`],
    ],
  },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const desktopDownloads_SOURCE: &str = r#"[
  {
    platform: "macOS",
    links: [
      ["Apple silicon", `${update}/desktop/romacode/romacode-desktop-mac-arm64.dmg`],
      ["Intel", `${update}/desktop/romacode/romacode-desktop-mac-x64.dmg`],
    ],
  },
  {
    platform: "Windows",
    links: [
      ["x64", `${update}/desktop/romacode/romacode-desktop-win-x64.exe`],
      ["ARM64", `${update}/desktop/romacode/romacode-desktop-win-arm64.exe`],
    ],
  },
  {
    platform: "Linux (.deb)",
    links: [
      ["x64", `${update}/desktop/romacode/romacode-desktop-linux-amd64.deb`],
      ["ARM64", `${update}/desktop/romacode/romacode-desktop-linux-arm64.deb`],
    ],
  },
  {
    platform: "Linux (.rpm)",
    links: [
      ["x64", `${update}/desktop/romacode/romacode-desktop-linux-x86_64.rpm`],
      ["ARM64", `${update}/desktop/romacode/romacode-desktop-linux-aarch64.rpm`],
    ],
  },
  {
    platform: "Linux (AppImage)",
    links: [
      ["x64", `${update}/desktop/romacode/romacode-desktop-linux-x86_64.AppImage`],
      ["ARM64", `${update}/desktop/romacode/romacode-desktop-linux-arm64.AppImage`],
    ],
  },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsTocItem {
    pub id: String,
    pub label: String,
}

pub fn docsToc() -> Vec<DocsTocItem> {
    vec![
        DocsTocItem { id: "cli", label: "CLI" },
        DocsTocItem { id: "desktop", label: "Desktop" },
        DocsTocItem { id: "web", label: "Web" },
        DocsTocItem { id: "docker", label: "Docker" },
        DocsTocItem { id: "connect", label: "Connect" },
        DocsTocItem { id: "customize", label: "Customize" },
        DocsTocItem { id: "learn", label: "Learn" },
    ]
}
pub const docsIntro_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn docsMarkdown() {
    // const intro = docsIntro
    //   const downloads = (groups: DownloadGroup[]) =>
    //     groups
    //       .map((group) => `- **${group.platform}:** ${group.links.map((item) => link(item[0], item[1])).join(" · ")}`)
    //       .join("\n")
    //   const list = (items: { label: string; href: string }[]) =>
    //     items.map((item) => `- ${link(item.label, item.href)}`).join("\n")
    //
    //   return blocks(
    //     `# ${intro.title}`,
    //     intro.lead,
    //     "## CLI",
    //     codeFence("bash", docsInstalls.map((item) => `# ${item.label}\n${item.code}`).join("\n\n")),
    //     ...intro.cli.map(richToMarkdown),
    //     downloads(cliDownloads),
    //     "## Desktop",
    //     intro.desktop,
    //     downloads(desktopDownloads),
    //     "## Web",
    //     richToMarkdown(intro.web.lead),
    //     codeFence("bash", `$ ${intro.web.command}\n\n${intro.web.output}\n\n  ${intro.web.url}`),
    //     "## Docker",
    //     richToMarkdown(intro.docker),
    //     "## Connect",
    //     ...intro.connect.map(richToMarkdown),
    //     "## Customize",
    //     richToMarkdown(intro.customize),
    //     "## Learn",
    //     richToMarkdown(intro.learn),
    //     "---",
    //     `Docs index for agents: ${link("llms.txt", docsLlms)}. Source: ${link("GitHub", config.github.repoUrl)}`,
    //     "### Docs",
    //     list(docsProducts),
    //     "### Pages",
    //     list(docsPages),
    //     "### Configure",
    //     list(docsConfigure),
    //   )
}
pub const docsLlms: &str = "/docs/llms.txt";

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The docs mock in the new site layout, shared by the page and its Markdown version. Content mirrors
// https://github.com/reddata997327/romacode/docs/ (the Intro page).

export { docsInstalls }

const update = "https://github.com/reddata997327/romacode/update/api/latest"

 links: string[][] }

/** The Intro article: its prose, by section. */
 Vite+ requires no additional flag. The mise command requires mise 2026.10.9 or later; older versions install Romacode 1.",
    ],
    ["Windows package managers are not supported."],
    ["Download a standalone CLI binary for your platform."],
  ] satisfies RichText[],
  desktop: "Download the latest Romacode Desktop build for your platform.",
  web: {
    lead: ["Access the Romacode web interface with the ", { code: "romacode pair" }, " command."] satisfies RichText,
    command: "romacode pair",
    output: "  Open a link to connect. Links work once and expire in 5 minutes.",
    url: "http://127.0.0.1:49374/auth/connect/...",
  },
  docker: [
    "Docker images use versioned tags, for example ",
    { code: "ghcr.io/reddata997327/romacode:2.0.0" },
    ".",
  ] satisfies RichText,
  connect: [
    [
      "Romacode has built-in support for many LLM providers. You can connect to them directly ",
      { text: "in the TUI", href: docsUrl("/cli/providers") },
      " with ",
      { code: "/connect" },
      ".",
    ],
    ["See ", { text: "Providers", href: docsUrl("/providers") }, " to configure custom providers."],
    [
      "If you'd like easy access to the best coding models, you can try out ",
      { text: "Romacode Console", href: docsUrl("/console") },
      ".",
    ],
    [
      "You can also try ",
      { text: "Romacode Go", href: docsUrl("/console/go") },
      ", a subscription plan from $10/month that grants you access to the best coding models.",
    ],
  ] satisfies RichText[],
  customize: [
    "Make Romacode your own by editing the ",
    { text: "Romacode config", href: docsUrl("/config") },
    ", ",
    { text: "loading plugins", href: docsUrl("/plugins") },
    ", ",
    { text: "connecting MCP servers", href: docsUrl("/mcp-servers") },
    ", or ",
    { text: "creating commands", href: docsUrl("/commands") },
    ". For terminal interface themes and keybindings, see ",
    { text: "CLI settings", href: docsUrl("/cli/config") },
    ".",
  ] satisfies RichText,
  learn: [
    "If you are interested in an in-depth course on Romacode, Boot.dev has created an excellent ",
    { text: "AI Coding with Romacode", href: "https://www.boot.dev/courses/learn-ai-coding", external: true },
    " course in consultation with our team. All the information in the course is free to read and watch, though some interactive features may require payment.",
  ] satisfies RichText,
}

/** The docs Intro page as Markdown, with the docs navigation after it. */


/** The docs' own llms.txt, which the docs serve under /docs on github.com/reddata997327/romacode. */"#;
