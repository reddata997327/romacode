//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/settings-transfer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal, onCleanup, Show } from "solid-js"
//   import { unwrap } from "solid-js/store"
//   import { exportDesignCopy, importDesignCopy } from "./design-mode"
//   import { historyGroup } from "./history"
//   import { themes } from "./icons"
//   import { copySelection } from "~/lib/clipboard"
//   import { importSiteSettings, siteSettings } from "./settings"
//   import { parseTransfer, transferJson } from "./transfer"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn SettingsTransfer(_props: String /* { theme: Theme; onTheme: (theme: Theme) => void } */) {
    // const [copied, setCopied] = createSignal(false)
    //   const [importing, setImporting] = createSignal(false)
    //   const [message, setMessage] = createSignal<{ kind: "success" | "error"; text: string }>()
    //   const timers: ReturnType<typeof setTimeout>[] = []
    //   onCleanup(() => timers.forEach(clearTimeout))
    //   let field: HTMLTextAreaElement | undefined
    //   let file: HTMLInputElement | undefined
    //
    //   const json = () =>
    //     transferJson({ settings: unwrap(siteSettings), designCopy: exportDesignCopy(), theme: props.theme })
    //
    //   const flash = (next: { kind: "success" | "error"; text: string }) => {
    //     setMessage(next)
    //     timers.push(setTimeout(() => setMessage((current) => (current === next ? undefined : current)), 3000))
    //   }
    //
    //   const copy = () => {
    //     const text = json()
    //     // The in-app browser denies the Clipboard API, so fall back to a selection copy, which only
    //     // needs the click.
    //     const done = () => {
    //       setCopied(true)
    //       timers.push(setTimeout(() => setCopied(false), 1500))
    //     }
    //     const fallback = () =>
    //       copySelection(text) ? done() : flash({ kind: "error", text: "Could not copy. Use Download." })
    //     if (!navigator.clipboard?.writeText) return fallback()
    //     navigator.clipboard.writeText(text).then(done, fallback)
    //   }
    //
    //   const download = () => {
    //     const url = URL.createObjectURL(new Blob([json()], { type: "application/json" }))
    //     const link = document.createElement("a")
    //     link.href = url
    //     link.download = "romacode-site-settings.json"
    //     document.body.append(link)
    //     link.click()
    //     link.remove()
    //     // Revoking at once can cancel the download before it starts in some browsers.
    //     timers.push(setTimeout(() => URL.revokeObjectURL(url), 1000))
    //   }
    //
    //   const apply = (text: string) => {
    //     const data = parseTransfer(text)
    //     // The settings and the copy undo as one step.
    //     const imported =
    //       !!data &&
    //       historyGroup(() => {
    //         if (!importSiteSettings(data.settings)) return false
    //         if (data.designCopy !== undefined) importDesignCopy(data.designCopy)
    //         return true
    //       }, "Import settings")
    //     if (!data || !imported) {
    //       flash({ kind: "error", text: "Not a valid settings export." })
    //       return
    //     }
    //     const theme = themes.find((item) => item === data.theme)
    //     if (theme) props.onTheme(theme)
    //     setImporting(false)
    //     flash({ kind: "success", text: "Settings imported." })
    // // ... (truncated 88 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Theme = (typeof themes)[number]

/** Settings › Export and Import: moves the settings, Design mode copy and theme between browsers as JSON. */"#;
