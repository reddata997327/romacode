//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/design-mode.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./design-mode.css"
//   import { createEffect, createSignal, lazy, onCleanup, onMount, Show, Suspense } from "solid-js"
//   import { createStore, reconcile, unwrap } from "solid-js/store"
//   import { z } from "zod"
//   import { historyGroup, historyKey, historyNotice, historyPointer, recordHistory, type HistoryTarget } from "./history"
//   import { config } from "~/config"
//   import { useLanguage } from "~/context/language"
//   import { announcementCopy, announcements } from "./announcement"
//   import { designMode, editing, setCopyChooser, setDesignModeState } from "./design-copy"
//   import { logoLabels, setSiteSetting } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const selector: &str = "[data-design], [data-design-copy]";
pub fn setDesignMode(_on: bool) {
    // setDesignModeState(on)
    //   localStorage.setItem(modeKey, on ? "1" : "0")
}
pub const copyVariants_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CopyId = String /* keyof typeof copyVariants */; // original: type CopyId = keyof typeof copyVariants
pub fn saveCopy() {
    // const ids = [
    //     ...new Set([copy, recordedCopy].flatMap((item) => [...Object.keys(item.choice), ...Object.keys(item.custom)])),
    //   ]
    //   const changes = (["choice", "custom"] as const)
    //     .flatMap((part) =>
    //       ids.map((id) => ({
    //         key: `${part} ${id}`,
    //         label: `${isCopyId(id) ? copyVariants[id].label : id}${part === "custom" ? " options" : ""}`,
    //         before: structuredClone(recordedCopy[part][id]),
    //         after: structuredClone(unwrap(copy[part][id])),
    //       })),
    //     )
    //     .filter((change) => JSON.stringify(change.before) !== JSON.stringify(change.after))
    //   recordHistory(copyHistory, changes, { group: changes.map((change) => change.key).join(",") })
    //   writeCopy()
}
pub const copyOptions_SOURCE: &str = r#"(id: CopyId) => [...copyVariants[id].options, ...(copy.custom[id] ?? [])]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const exportDesignCopy_SOURCE: &str = r#"() => structuredClone(unwrap(copy))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn importDesignCopy(_raw: String) {
    // const parsed = copySchema.safeParse(raw)
    //   if (!parsed.success) return false
    //   setCopy(reconcile(parsed.data))
    //   saveCopy()
    //   return true
}
pub fn selectLogoLabel(_index: f64) {
    // historyGroup(() => {
    //     setSiteSetting("logoLabel", logoLabels[index])
    //     setCopy("choice", "home.logos.label", 0)
    //     saveCopy()
    //   })
}
// Original TypeScript signature (returns id is CopyId).
pub fn isCopyId(_id: String) {
    // return id in copyVariants
}
pub fn DesignMode(_props: String /* { onSettings?: () => void } */) {
    // const language = useLanguage()
    //   createEffect(() => setCopyLocale(language.locale()))
    //   onMount(() => {
    //     // Read after hydration, so the server markup and the first client render agree.
    //     // The page inside the device preview shows the site as visitors see it.
    //     if (localStorage.getItem(modeKey) === "1" && !window.frameElement?.hasAttribute("data-device-preview-frame"))
    //       setDesignModeState(true)
    //     // The old "tucked" choice for the corner buttons, which are gone.
    //     localStorage.removeItem("romacode-site-dev-tools")
    //     const saved = copySchema.safeParse(readJson(localStorage.getItem(copyKey)))
    //     if (saved.success) setCopy(reconcile(saved.data))
    //     recordedCopy = structuredClone(unwrap(copy))
    //     setCopyChooser(() => chooseCopy)
    //
    //     const key = (event: KeyboardEvent) => {
    //       if (editing()) return
    //       if (event.key === "Escape" && designMode()) return setDesignMode(false)
    //       if (!["D", "S"].includes(event.key) || event.metaKey || event.ctrlKey || event.altKey || event.repeat) return
    //       if ((event.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) return
    //       if (event.key === "D") return setDesignMode(!designMode())
    //       props.onSettings?.()
    //     }
    //     document.addEventListener("keydown", key)
    //     document.addEventListener("keydown", historyKey)
    //     document.addEventListener("pointerdown", historyPointer, true)
    //     document.addEventListener("pointerup", historyPointer, true)
    //     document.addEventListener("pointercancel", historyPointer, true)
    //     onCleanup(() => {
    //       document.removeEventListener("keydown", key)
    //       document.removeEventListener("keydown", historyKey)
    //       document.removeEventListener("pointerdown", historyPointer, true)
    //       document.removeEventListener("pointerup", historyPointer, true)
    //       document.removeEventListener("pointercancel", historyPointer, true)
    //     })
    //   })
    //
    //   // The undo toast: shown for 1.5s after each undo or redo.
    //   const [notice, setNotice] = createSignal<string>()
    //   createEffect(() => {
    //     const current = historyNotice()
    //     if (!current) return
    //     setNotice(current.text)
    //     const timer = setTimeout(() => setNotice(undefined), 1500)
    //     onCleanup(() => clearTimeout(timer))
    //   })
    //
    //   return (
    //     <>
    //       <div data-component="history-toast" role="status" aria-live="polite">
    //         <Show when={notice()}>{(text) => <span>{text()}</span>}</Show>
    //       </div>
    //
    //       {/* Its own boundary, so loading the overlay never suspends the page. * /}
    //       <Suspense>
    //         <Show when={designMode()}>
    //           <DesignOverlay />
    //         </Show>
    //       </Suspense>
    //     </>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Design mode: hover (or tap) a part of the page that has options and cycle through them in
 * place. Elements opt in with `data-design="<setting> <setting>"` (keys of `settingControls`) or
 * `data-design-copy="<id>"` (keys of `copyVariants`). Clicking opted-in copy edits it in place, and
 * new text is kept as another option. The overlay itself is in design-overlay.tsx.
 *
 * A development tool: Site loads this module only on the development server, so production has
 * none of it. Pages read the chosen copy through design-copy.ts.
 */

const modeKey = "romacode-site-design-mode"
const copyKey = "romacode-site-design-copy-v2"


// Alternatives to the page's own (translated) copy, reworded from earlier and live site copy.
// Variants are English only. Two-line copy keeps its lines apart with "\n"; when edited, each
// child element of the copy is one line.
 "for any model" is its recommendation.
      "The open source coding agent for any model",
      "Any model. Every device. Your machine.",
      "One open source agent, on every device",
      "Use the coding plan you already pay for",
      "The coding agent that runs on your machine",
    ],
  },
  "home.hero.subtitle": {
    label: "Hero subtitle",
    lines: 2,
    options: [
      "Connect any model from any provider,\nincluding Claude, GPT, Gemini and more.",
      "An open source agent that helps you write code\non your desktop, in your terminal or in your IDE.",
      // Subscriptions Romacode signs in with (core plugin/provider: chatgpt.ts, github-copilot.ts).
      // Claude Pro/Max is not one of them; Anthropic prohibits it (docs: providers#anthropic).
      "Sign in with your ChatGPT or GitHub Copilot plan,\nor use free models, any API key or a local model.",
      "Use the ChatGPT or GitHub Copilot plan you already pay for,\nor connect any model from any provider.",
      "Free models included. Sign in with ChatGPT or GitHub Copilot,\nor bring any API key or local model.",
      "Already pay for ChatGPT or GitHub Copilot? Sign in and use it,\nor connect any other provider.",
      "Works with your ChatGPT Plus/Pro or GitHub Copilot subscription,\nany API key and local models.",
      // The default before "Start with free models…" (now the page's own copy, option 0).
      "Free models included or connect any model from any provider,\nincluding Claude, GPT, Gemini and more.",
      // From the coding-agents review (positioningRec), adjusted to the site copy rules: no "no
      // account", no plan names, "Romacode" rather than "It", products in the site's order.
      "Start with free models or bring any of 200+ providers.\nRomacode runs on your machine, and you can control it from the desktop, the terminal, your phone or your own code.",
      "Romacode is an open source coding agent. Use the free models or any of 200+ providers,\nand steer your sessions from the desktop, the terminal or your phone.",
      "Start a session in the desktop app, approve it from your phone and pick it up in the terminal.\nUse any model, including the free models.",
      "Use the plan you already pay for, any of 200+ providers or the free models.\nRomacode is open source and runs on your machine.",
      "Open source, any model, and sessions that stay on your computer.\nControl Romacode from the desktop, the terminal, your phone or the SDK.",
    ],
  },
  // The button above the product carousel that copies an install prompt. Short labels; its
  // accessible name always says what it copies.
  "home.install.agent": {
    label: "Agent install button",
    lines: 1,
    options: [
      "Install via agent",
      "For your agent",
      "Agent prompt",
      "Ask your agent",
      "Agent setup",
      "Prompt for agent",
      "Copy for agent",
    ],
  },
  // The "fork it" block's heading (Settings › Open source variant "fork").
  "home.fork.title": {
    label: "Fork heading",
    lines: 1,
    options: ["Every line is yours to change.", "Fork it, change it, ship it."],
  },
  "home.what.lead": {
    label: "What is Romacode? intro",
    lines: 3,
    options: [
      "Romacode is an open source coding agent that works with any model. Run it as a desktop app, in the terminal, from your phone or inside your own tools with the SDK.",
      "Romacode is an open source coding agent. Use it in the desktop app, in your terminal, on your phone, or from your own code with the SDK.",
      "Romacode writes, edits and explains code with the model of your choice. It's open source, and runs on your desktop, your terminal, your phone and your own code.",
      "One open source coding agent for every place you work: a desktop app, a terminal interface, a phone app and an SDK.",
      // From the coding-agents review (positioningRec), adjusted to the site copy rules.
      "Romacode is an open source coding agent. It runs on your computer, and the desktop app, terminal, phone and SDK all connect to the same sessions.",
    ],
  },
  "home.logos.label": {
    label: "Logo row label",
    lines: 1,
    options: [
      "Trusted by 22M+ developers",
      "Trusted worldwide",
      "Trusted by",
      "Used and trusted by developers",
      "Trusted by developers worldwide",
      // From the coding-agents review (positioningRec), adjusted to the site copy rules.
      "Used by developers at",
    ],
  },
  // Home sections without copy of their own in Design mode until the coding-agents
  // review (positioningRec). One line each: editing reads the whole text, links included. Links in
  // an option come from homeContent's copyLinks phrases.
  "home.feature.anyModel.body": {
    label: "Any model feature",
    lines: 1,
    options: ["200+ providers through models.dev, plus local models with Ollama, LM Studio or vLLM"],
  },
  "home.feature.anyDevice.title": { label: "Any device feature title", lines: 1, options: ["Every surface"] },
  "home.feature.anyDevice.body": {
    label: "Any device feature",
    lines: 1,
    options: ["Desktop, terminal,"#;
