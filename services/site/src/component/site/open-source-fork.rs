//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/open-source-fork.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Rich } from "./rich-text"
//   import { rich } from "~/i18n/rich"
//   import { useI18n } from "~/context/i18n"
//   import "./open-source-fork.css"
//   import { createSignal, For, onCleanup } from "solid-js"
//   import { docsUrl } from "~/lib/docs"
//   import { designCopy } from "./design-copy"
//   import { revealMotion } from "./reveal"
//   import { createWash } from "./use-wash"
//   import { siteSettings } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn OpenSourceFork() {
    // const i18n = useI18n()
    //   let terminal: HTMLDivElement | undefined
    //   const wash = createWash(() => terminal)
    //   const [copied, setCopied] = createSignal(false)
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   onCleanup(() => clearTimeout(timer))
    //
    //   const copy = () => {
    //     const commands = transcript.filter((line) => line.kind === "command").map((line) => line.text)
    //     void navigator.clipboard.writeText(commands.join("\n")).then(() => {
    //       clearTimeout(timer)
    //       setCopied(true)
    //       timer = setTimeout(() => setCopied(false), 1500)
    //     })
    //   }
    //
    //   // Each line starts once the one before has had time to type.
    //   const delay = (index: number) => {
    //     const start = wash.start()
    //     if (start === undefined) return undefined
    //     return Math.max(0, Math.round(start + index * 240 - performance.now()))
    //   }
    //
    //   return (
    //     <div data-component="oss-fork" data-design="ossVariant">
    //       <h3 data-slot="heading" data-design-copy="home.fork.title">
    //         {designCopy("home.fork.title", i18n.t("home.fork.title"))}
    //       </h3>
    //       <div
    //         data-slot="terminal"
    //         data-funnel-copy="fork"
    //         ref={terminal}
    //         data-entrance
    //         data-mounted={wash.mounted() ? "" : undefined}
    //         data-reveal={wash.armed() ? "" : undefined}
    //         data-armed={wash.armed() ? "" : undefined}
    //         data-animation={wash.armed() ? "type" : undefined}
    //         style={wash.armed() ? revealMotion("type", siteSettings.logoTuning) : undefined}
    //       >
    //         <div data-slot="bar">
    //           <span>{i18n.t("home.install.terminal")}</span>
    //           <button type="button" data-slot="copy" aria-live="polite" onClick={copy}>
    //             {copied() ? i18n.t("site.action.copied") : i18n.t("home.fork.copy")}
    //           </button>
    //         </div>
    //         <pre>
    //           <code>
    //             <For each={transcript}>
    //               {(line, index) => (
    //                 <span
    //                   data-slot="brand"
    //                   data-kind={line.kind}
    //                   data-state={delay(index()) === undefined ? undefined : "in"}
    //                   style={
    //                     delay(index()) === undefined
    //                       ? undefined
    //                       : { "--logo-delay": `${delay(index())}ms`, "--wipe-delay": `${delay(index())}ms` }
    //                   }
    //                 >
    //                   <span data-slot="mark">
    // // ... (truncated 33 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The steps from CONTRIBUTING.md (Development: Bun 1.3 or newer, `bun install`, `bun dev [directory]`),
// after `gh repo fork --clone`. Output lines are what gh and git print (gh's "✓" marks left out);
// comments explain.
const transcript = [
  { kind: "command", text: "gh repo fork reddata997327/romacode --clone" },
  { kind: "output", text: "Created fork you/romacode" },
  { kind: "output", text: "Cloning into 'romacode'..." },
  { kind: "output", text: "Cloned fork" },
  { kind: "command", text: "cd romacode" },
  { kind: "command", text: "bun install" },
  { kind: "comment", text: "# Bun 1.3 or newer" },
  { kind: "command", text: "bun dev ." },
  { kind: "comment", text: "# runs the CLI and TUI from your fork" },
] as const

/**
 * Settings › Open source variant "fork": a "fork it" block under the open source proof. A short
 * terminal transcript of forking and running Romacode types in, line by line, the first time it
 * scrolls into view (the shared entrance, reveal.ts, in its "type" style; static with reduced
 * motion), beside three things a fork lets you do. In development it always renders and the
 * section's data-oss-variant (set before first paint from Settings) shows it; production renders it
 * only when "fork" is the default (index.tsx, script/fold-settings.ts).
 */"#;
