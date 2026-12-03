//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/console-api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { config } from "~/config"
//   import { androidSoon, installs, mobileStores, sdkDocs } from "~/component/site/product-data"
//   import { docsConfigure, docsPages, docsProducts } from "~/lib/docs-content"
//   import { desktopBuilds, desktopInstall, detectOS, getDownloadHref } from "~/lib/download"
//   import { detectPlatform } from "~/lib/platform"
//   import { modules, type Letter } from "~/lib/font-content"
//   import { freeModels } from "~/lib/get-started"
//   import { sdkInstalls } from "~/lib/install-commands"
//   import { liteQuitKey } from "~/lib/console-stub"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn install() {
    // const colors = matchMedia("(prefers-color-scheme: dark)").matches ? brand.dark : brand.light
    //   const say = (...parts: [string, string?][]) =>
    //     console.log(
    //       parts.map((part) => `%c${part[0]}`).join(""),
    //       ...parts.map((part) => mono + (part[1] ?? `color:${colors.text}`)),
    //     )
    //   const dim = `color:${colors.dim}`
    //   const strong = `color:${colors.code}`
    //   const url = (path: string) => (path.startsWith("http") ? path : `${location.origin}${path}`)
    //   const os = detectOS()
    //   const builds = desktopBuilds.map((build) => ({
    //     id: buildIds[build.id] ?? build.id,
    //     label: buildLabels[build.id] ?? build.id,
    //     url: url(getDownloadHref(build.id)),
    //   }))
    //   const command = (id: string) => installs.find((item) => item.id === id)?.command
    //   const forThisComputer =
    //     os === "Windows" ? ["npm", "bun"] : os === "macOS" ? ["brew", "curl"] : ["curl", "npm", "paru"]
    //
    //   const manifest = {
    //     site: location.origin,
    //     about: "Romacode, the open source coding agent",
    //     pages: {
    //       product: url("/product"),
    //       docs: url(docsTopics[0].href),
    //       changelog: url("/changelog"),
    //       console: url("/console"),
    //       models: url("/console/models"),
    //       data: url("/data"),
    //       subscriptions: url("/console/go"),
    //       discord: config.social.discord,
    //     },
    //     agents: {
    //       llms: url("/llms.txt"),
    //       llmsFull: url("/llms-full.txt"),
    //       markdown: "add .md to a page URL, or send Accept: text/markdown",
    //       sitemap: url("/sitemap.xml"),
    //       releases: { rss: url("/changelog.xml"), json: url("/changelog.json") },
    //       openapi: url("/openapi.json"),
    //     },
    //     install: { ...Object.fromEntries(installs.map((item) => [item.id, item.command])), cask: desktopInstall.command },
    //     desktop: Object.fromEntries(builds.map((build) => [build.id, build.url])),
    //     mobile: url("/mobile"),
    //     sdk: { install: sdkInstalls[0].command, docs: url(sdkDocs) },
    //     source: config.github.repoUrl,
    //   }
    //
    //   const printInstall = (id?: string) => {
    //     if (id) {
    //       const found = command(id)
    //       if (!found) return say([`Try one of: ${installs.map((item) => item.id).join(", ")}`, dim])
    //       say(["› ", dim], [found, strong])
    //       return found
    //     }
    //     say([`Install Romacode${os ? ` on ${os}` : ""}:`, dim])
    //     forThisComputer.forEach((id) => say(["› ", dim], [command(id) ?? "", strong], [`   # ${id}`, dim]))
    //     say(["Others: romacode.install('npm' | 'bun' | 'brew' | 'paru' | 'curl'). Pick one: romacode.install.pick()", dim])
    //     return command(forThisComputer[0])
    //   }
    //
    // // ... (truncated 13 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// window.romacode: a small console API for developers who open DevTools on the site. The page's
// stub (console-stub.ts, Settings › Other › Console API) loads this module when someone types
// `romacode`. romacode.try() and romacode.install.pick() load Text.js console apps from /textjs/
// (services/site/textjs) on demand, so React and Text.js never enter the site's own bundles.
//
// Romacode Lite also starts on its own once a visitor shows they want the console: DevTools docks,
// they press a DevTools shortcut on the page, or it already started in this tab. Text.js's
// onConsoleIntent (in the stub) watches for that; its ~2 kB chunk is all a desktop visitor
// downloads until then, and touch screens skip it. Quitting Lite turns this off for the browser
// until romacode.try().

const brand = {
  light: { open: "#626262", code: "#1f1f1f", inner: "#d2d2d2", text: "#333333", dim: "#737373", link: "#3b5cf6" },
  dark: { open: "#aeaeae", code: "#eeeeee", inner: "#4b4b4b", text: "#c8c8c8", dim: "#8a8a8a", link: "#6b8fff" },
}
const mono = "font-family: ui-monospace, Menlo, Consolas, monospace;"
const buildLabels: Record<string, string> = {
  "darwin-aarch64-dmg": "macOS (Apple Silicon)",
  "darwin-x64-dmg": "macOS (Intel)",
  "windows-x64-nsis": "Windows (x64)",
  "windows-aarch64-nsis": "Windows (ARM64)",
  "linux-x64-deb": "Linux (.deb, x64)",
  "linux-aarch64-deb": "Linux (.deb, ARM64)",
  "linux-x64-rpm": "Linux (.rpm, x64)",
  "linux-aarch64-rpm": "Linux (.rpm, ARM64)",
  "linux-x64-appimage": "Linux (AppImage, x64)",
  "linux-aarch64-appimage": "Linux (AppImage, ARM64)",
}
const buildIds: Record<string, string> = {
  "darwin-aarch64-dmg": "mac-arm",
  "darwin-x64-dmg": "mac-intel",
  "windows-x64-nsis": "windows",
  "windows-aarch64-nsis": "windows-arm",
  "linux-x64-deb": "deb",
  "linux-aarch64-deb": "deb-arm",
  "linux-x64-rpm": "rpm",
  "linux-aarch64-rpm": "rpm-arm",
  "linux-x64-appimage": "appimage",
  "linux-aarch64-appimage": "appimage-arm",
}
const docsTopics = [...docsPages, ...docsConfigure, ...docsProducts.filter((item) => item.label !== "V1")]

 onExit: () => void }) => Promise<{ stop: () => void }>
    }>("lite").then((app) =>
      app.start({
        away: () => away,
        onExit: () => {
          lite = undefined
          localStorage.setItem(liteQuitKey, "1")
          void import("@textjs/core/experimental").then((textjs) =>
            sessionStorage.removeItem(textjs.CONSOLE_INTENT_KEY),
          )
          greet(colors, say)
          say([
            "Romacode Lite won't start on its own in this browser again. Type romacode.try() to bring it back.",
            dim,
          ])
        },
      }),
    )
    lite.finally(() => window.removeEventListener("blur", blur)).catch(() => (lite = undefined))
    return lite
  }

  const pick = async () => {
    // Two apps can't share the console: the picker takes it from Romacode Lite.
    await lite?.then((app) => app.stop()).catch(() => undefined)
    lite = undefined
    say(["Click an empty part of the page, then use ↑ ↓ and Enter: keys reach the console app through the page.", dim])
    const options = [
      ...installs.map((item) => ({ value: item.command, label: item.id, description: item.command })),
      ...builds.map((build) => ({ value: build.url, label: `desktop ${build.id}`, description: build.label })),
      { value: desktopInstall.command, label: "desktop cask", description: desktopInstall.command },
    ]
    const picker = await textjs<{ pick: (input: unknown) => Promise<string | undefined> }>("picker").catch(
      () => undefined,
    )
    if (!picker) {
      say(["The picker couldn't load here, so here are the commands instead.", dim])
      return printInstall()
    }
    const chosen = await picker.pick({ options, selected: command(forThisComputer[0]), dark: colors === brand.dark })
    if (!chosen) return
    const copied = await navigator.clipboard.writeText(chosen).then(
      () => true,
      () => false,
    )
    say([copied ? "Copied: " : "Copy this: ", dim], [chosen, strong])
    return chosen
  }

  const api = {
    help() {
      console.table({
        "romacode.install()": "the install command for this computer",
        "romacode.install('brew')": "or one of: curl, npm, bun, brew, paru",
        "romacode.install.pick()": "choose one with the arrow keys and copy it",
        "romacode.download()": "desktop builds; download('mac-arm') starts one",
        "romacode.mobile()": androidSoon
          ? "the iPhone app on the App Store, Android coming soon"
          : "the iPhone and Android apps",
        "romacode.sdk()": "the TypeScript SDK",
        "romacode.models()": "the free models, live from models.dev",
        "romacode.docs('agents')": "open a docs page; docs() lists them",
        "romacode.agents()": "this site, for agents",
        "romacode.contribute()": "help build Romacode",
        "romacode.manifest": "all of the above, as one object",
        "romacode.try()": "Romacode Lite in this console: a sandbox, nothing to install",
      })
    },
    install: Object.assign(
      (input?: string | { interactive?: boolean }) =>
        typeof input === "object" && input.interactive
          ? pick()
          : printInstall(typeof input === "string" ? input : undefined),
      { pick },
    ),
    download(id?: string) {
      if (id) {
        const build = builds.find((item) => item.id === id)
        if (!build) return say([`Try one of: ${builds.map((item) => item.id).join(", ")}`, dim])
        window.open(build.url, "_blank", "noopener")
        return build.url
      }
      console.table(Object.fromEntries(builds.map((build) => [build.id, { build: build.label, url: build.url }])))
      say(["Homebrew: ", dim], [desktopInstall.command, strong])
      return builds.map((build) => build.url)
    },
    mobile() {
      const devices = (soon: boolean) =>
        mobileStores.filter((store) => store.soon === soon).map((store) => store.device)
      say"#;
