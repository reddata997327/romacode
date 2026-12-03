//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/install-commands.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const installs_SOURCE: &str = r#"[
  { id: "curl", name: "Script", command: "curl -fsSL https://github.com/reddata997327/romacode/v2/install | bash" },
  { id: "npm", name: "npm", command: "npm install -g @romacode/cli" },
  { id: "bun", name: "Bun", command: "bun install -g --trust @romacode/cli" },
  { id: "brew", name: "Homebrew", command: "brew install reddata997327/tap/romacode-v2" },
  { id: "paru", name: "AUR", command: "paru -S romacode-beta" },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const docsInstalls_SOURCE: &str = r#"[
  { label: "curl", code: installs[0].command },
  { label: "homebrew", code: installs[3].command },
  { label: "npm", code: installs[1].command },
  { label: "bun", code: installs[2].command },
  { label: "pnpm", code: "pnpm add -g --allow-build=@romacode/cli @romacode/cli" },
  { label: "yarn", code: "yarn global add @romacode/cli" },
  { label: "vite+", code: "vp install -g @romacode/cli" },
  { label: "aur", code: installs[4].command },
  { label: "mise", code: "mise use -g romacode" },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SdkInstallsItem {
    pub id: String,
    pub command: String,
}

pub fn sdkInstalls() -> Vec<SdkInstallsItem> {
    vec![
        SdkInstallsItem { id: "npm", command: "npm i @romacode/sdk" },
        SdkInstallsItem { id: "bun", command: "bun add @romacode/sdk" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DesktopInstallItem {
    pub id: String,
    pub command: String,
}

pub fn desktopInstall() -> Vec<DesktopInstallItem> {
    vec![
        DesktopInstallItem { id: "cask", command: "brew install --cask romacode-desktop" },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every Romacode install command the site shows: the home install row, the Terminal, Mini and SDK
// pages, the docs, llms.txt, the view-source comment, voice answers and the console API.
// Checked on 5 Nov 2026 against the release workflow on origin/dev (.github/release/publish-npm.sh,
// publish-homebrew.sh, publish-aur.sh, the repo's install script) and the live registries, where each
// one installed Romacode 2.2.5:
// - npm: @romacode/cli, dist-tag latest = 2.2.5. Its postinstall links the platform binary, so Bun
//   needs --trust and pnpm needs --allow-build. mise resolves `romacode` to npm:@romacode/cli.
// - https://github.com/reddata997327/romacode/v2/install reads github.com/reddata997327/romacode/update/api/latest/cli/npm (@romacode/cli 2.2.5).
// - Homebrew: reddata997327/tap/romacode-v2 = 2.2.5. AUR: romacode-beta = 2.2.5-1.
// Romacode 1 still lives under the old names: the romacode npm package (1.19.5),
// https://github.com/reddata997327/romacode/install, reddata997327/tap/romacode (1.19.5) and the romacode-bin AUR package
// (1.19.5). test/install-commands.test.ts keeps them out of the site.

/** The home install row, the Terminal and Mini pages, llms.txt, the console API and the view-source comment. */
/** The docs intro's install tabs: every channel that installs Romacode 2. */
/** The v2 SDK (@romacode/sdk, dist-tag latest = 2.2.5). */
/** The desktop app's Homebrew cask (romacode-desktop = 2.2.5). */"#;
