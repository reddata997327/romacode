//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/form.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createStore, unwrap } from "solid-js/store"
//   import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js"
//   import { usePaste, useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import {
//   import { openUrl } from "@romacode/util/open"
//   import { useTheme } from "../../context/theme"
//   import type { FormAnswer, FormField, FormValue } from "@romacode/client"
//   import { useData, type FormWithLocation } from "../../context/data"
//   import { useClipboard } from "../../context/clipboard"
//   import { SplitBorder } from "../../ui/border"
//   import { useDialog } from "../../ui/dialog"
//   import { useToast } from "../../ui/toast"
//   import { Keymap } from "../../context/keymap"
//   import { useInteractivity } from "../../context/interactivity"
//   import { useCursorStyle } from "../../config"
//   import { errorMessage } from "../../util/error"
//   import {
//   import type { FormAnswerField } from "../../util/form"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FORM_MODE: &str = "form";
pub fn FormPrompt(_props: String /* { form: FormWithLocation } */) {
    // const data = useData()
    //   const theme = useTheme()
    //   const renderer = useRenderer()
    //   const dimensions = useTerminalDimensions()
    //   const dialog = useDialog()
    //   const keymap = Keymap.use()
    //   const enabled = useInteractivity()
    //   const active = () => enabled() && dialog.stack.length === 0 && keymap.mode.current() === FORM_MODE
    //   const cursorStyle = useCursorStyle()
    //   const clipboard = useClipboard()
    //   const toast = useToast()
    //   const configuredFields = props.form.fields.filter(isFormAnswerField)
    //   const initial = formInitialValues(props.form.fields)
    //   const draft = drafts.get(props.form.id)
    //   drafts.delete(props.form.id)
    //
    //   const [tabHover, setTabHover] = createSignal<number | "confirm" | null>(null)
    //   const [reviewContentHeight, setReviewContentHeight] = createSignal(0)
    //   const [store, setStore] = createStore<FormDraft>(
    //     draft ?? {
    //       tab: 0,
    //       answers: initial.answers,
    //       custom: initial.custom,
    //       externalReady: {},
    //       selected: formSelected(configuredFields[0], configuredFields[0]?.default),
    //       editing: false,
    //       error: "",
    //     },
    //   )
    //
    //   let textarea: TextareaRenderable | undefined
    //   const [inputTarget, setInputTarget] = createSignal<TextareaRenderable>()
    //   let review: ScrollBoxRenderable | undefined
    //
    //   const message = createMemo(() => {
    //     const value = props.form.metadata?.["message"]
    //     return typeof value === "string" ? value : undefined
    //   })
    //   const fields = createMemo(() => {
    //     const answers: Record<string, FormValue | undefined> = {}
    //     return props.form.fields.filter((field) => {
    //       if (field.type === "external") return true
    //       const active = (field.when ?? []).every((when) => {
    //         const value = answers[when.key]
    //         if (value === undefined) return false
    //         const hit = Array.isArray(value) ? value.some((item) => item === when.value) : value === when.value
    //         return when.op === "eq" ? hit : !hit
    //       })
    //       if (active) answers[field.key] = store.answers[field.key]
    //       return active
    //     })
    //   })
    //   const single = createMemo(() => {
    //     const list = fields()
    //     if (list.length !== 1) return false
    //     const field = list[0]
    //     if (field.type === "external") return false
    //     return field.type === "boolean" || (field.type === "string" && field.options !== undefined)
    //   })
    //   const tabs = createMemo(() => (single() ? 1 : fields().length + 1))
    // // ... (truncated 1056 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function truncate(label: string, max: number) {
  return label.length > max ? label.slice(0, max - 1).trimEnd() + "…" : label
}

type FormDraft = {
  tab: number
  answers: Record<string, FormValue | undefined>
  custom: Record<string, string | undefined>
  externalReady: Record<string, boolean>
  selected: number
  editing: boolean
  error: string
}

// Holds in-progress answers per form across FormPrompt remounts, since the
// session route is keyed by sessionID and unmounts on tab switch. Mirrors
// component/prompt/draft-stash.ts: a draft is consumed on take.
const drafts = new Map<string, FormDraft>()"#;
