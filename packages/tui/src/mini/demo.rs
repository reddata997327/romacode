//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/demo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import type { JsonValue, SessionMessageAssistantTool } from "@romacode/client/promise"
//   import { parseSlashHead } from "../prompt/parse"
//   import { writeSessionOutput } from "./stream"
//   import { toolCommit, toolFinalPhase } from "./stream-v2.subagent"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn createRunDemo(_input: Input) {
    // const state: State = {
    //     id: input.sessionID,
    //     thinking: input.thinking,
    //     footer: input.footer,
    //     msg: 0,
    //     part: 0,
    //     call: 0,
    //     perm: 0,
    //     form: 0,
    //     perms: new Map(),
    //     forms: new Map(),
    //     started: new Set(),
    //   }
    //
    //   const start = async (): Promise<void> => {
    //     intro(state)
    //   }
    //
    //   const prompt = async (line: RunPrompt, signal?: AbortSignal): Promise<boolean> => {
    //     const text = line.text.trim()
    //     const head = parseSlashHead(text)
    //     const list = head?.arguments.split(/\s+/).filter(Boolean) ?? []
    //     const cmd = head ? `/${head.name}` : ""
    //
    //     clearSubagent(state.footer)
    //
    //     if (line.mode !== "shell" && ["/help", "/permission", "/form", "/fmt"].includes(cmd)) {
    //       state.footer.append({
    //         kind: "user",
    //         text: line.text,
    //         phase: "start",
    //         source: "system",
    //         messageID: line.messageID,
    //       })
    //     }
    //
    //     if (cmd === "/help") {
    //       intro(state)
    //       return true
    //     }
    //
    //     if (cmd === "/permission") {
    //       const kind = permissionKind(list[0])
    //       if (!kind) {
    //         note(state.footer, `Pick a permission kind: ${PERMISSIONS.join(", ")}`)
    //         return true
    //       }
    //
    //       emitPermission(state, kind)
    //       return true
    //     }
    //
    //     if (cmd === "/form") {
    //       const kind = formKind(list[0])
    //       if (!kind) {
    //         note(state.footer, `Pick a form kind: ${FORMS.join(", ")}`)
    //         return true
    //       }
    //
    //       emitForm(state, kind)
    // // ... (truncated 89 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Demo mode for testing direct interactive mode without a real SDK.
//
// Enabled with `--demo`. Intercepts prompt submissions and drives the same
// presentation commits and footer actions as the live transport. This
// lets you test scrollback formatting, permission UI, canonical Form UI, and tool
// snapshots without making actual model calls. Pass a demo slash command as
// the initial interactive message to trigger a preview immediately.
//
// Slash commands:
//   /permission [kind] → triggers a permission request variant
//   /form [kind]       → triggers a canonical Form request variant
//   /fmt <kind>   → emits a specific tool/text type (text, reasoning, shell,
//                   write, edit, patch, subagent, todo, question, error, mix)
//
// Demo mode handles permission and Form replies locally, completing or failing
// the synthetic tool parts through the same callbacks used by the live footer.






const KINDS = [
  "motion",
  "markdown",
  "table",
  "text",
  "reasoning",
  "shell",
  "write",
  "edit",
  "patch",
  "subagent",
  "todo",
  "question",
  "error",
  "mix",
]
const PERMISSIONS = ["edit", "shell", "read", "subagent", "external", "doom"] as const
const FORMS = ["question", "external"] as const

type PermissionKind = (typeof PERMISSIONS)[number]
type FormKind = (typeof FORMS)[number]

function permissionKind(value: string | undefined): PermissionKind | undefined {
  const next = (value || "edit").toLowerCase()
  return PERMISSIONS.find((item) => item === next)
}

function formKind(value: string | undefined): FormKind | undefined {
  const next = (value || "question").toLowerCase()
  return FORMS.find((item) => item === next)
}

const SAMPLE_MARKDOWN = [
  "# Direct Mode Demo",
  "",
  "This is a realistic assistant response for direct-mode formatting checks.",
  "It mixes **bold**, _italic_, `inline code`, links, code fences, and tables in one streamed reply.",
  "",
  "## Summary",
  "",
  "- Restored the final markdown flush so the last block is committed on idle.",
  "- Switched markdown scrollback commits back to top-level block boundaries.",
  "- Added footer-level regression coverage for split-footer rendering.",
  "",
  "## Status",
  "",
  "| Area | Before | After | Notes |",
  "| --- | --- | --- | --- |",
  "| Direct mode | Missing final rows | Stable | Final markdown block now flushes on idle |",
  "| Tables | Dropped in streaming mode | Visible | Block-based commits match the working OpenTUI demo |",
  "| Tests | Partial coverage | Broader coverage | Includes a footer-level split render capture |",
  "",
  "> This sample intentionally includes a wide table so you can spot wrapping and commit bugs quickly.",
  "",
  "```ts",
  "const result = { markdown: true, tables: 2, stable: true }",
  "```",
  "",
  "## Files",
  "",
  "| File | Change |",
  "| --- | --- |",
  "| `scrollback.surface.ts` | Align markdown commit logic with the split-footer demo |",
  "| `footer.ts` | Keep active surfaces across footer-height-only resizes |",
  "| `footer.test.ts` | Capture real split-footer markdown payloads during idle completion |",
  "",
  "Next step: run `/fmt table` if you want a tighter table-only sample.",
].join("\n")

const SAMPLE_TABLE = [
  "# Table Sample",
  "",
  "| Kind | Example | Notes |",
  "| --- | --- | --- |",
  "| Pipe | `A\\|B` | Escaped pipes should stay in one cell |",
  "| Unicode | `漢字` | Wide characters should remain aligned |",
  "| Wrap | `LongTokenWithoutNaturalBreaks_1234567890` | Useful for width stress |",
  "| Status | done | Final row should still appear after idle |",
].join("\n")

type Ref = {
  msg: string
  call: string
  tool: string
  input: Record<string, JsonValue>
  start: number
}

type FormRequest = {
  ref: Ref
  kind: FormKind
  request: MiniFormRequest
}

type Perm = {
  ref: Ref
  done: {
    output: string
    metadata?: Record<string, JsonValue>
  }
}

type Permit = {
  ref: Ref
  permission: string
  patterns: string[]
  metadata?: MiniPermissionRequest["metadata"]
  always: string[]
  done: Perm["done"]
}

type State = {
  id: string
  thinking: boolean
  footer: FooterApi
  msg: number
  part: number
  call: number
  perm: number
  form: number
  perms: Map<string, Perm>
  forms: Map<string, FormRequest>
  started: Set<string>
  motion?: AbortController
}

type Input = {
  sessionID: string
  thinking: boolean
  footer: FooterApi
}

function note(footer: FooterApi, text: string): void {
  footer.append({
    kind: "system",
    text,
    phase: "start",
    source: "system",
  })
}

function clearSubagent(footer: FooterApi): void {
  footer.event({
    type: "stream.subagent",
    state: {
      tabs: [],
      details: {},
      permissions: [],
      forms: [],
    },
  })
}

function showSubagent(
  state: State,
  input: {
    sessionID: string
    label: string
    description: string
    status: "running" | "completed" | "cancelled" | "error"
    title?: string
    commits: StreamCommit[]
  },
) {
  state.footer.event({
    type: "stream.subagent",
    state: {
      tabs: [
        {
          sessionID: input.sessionID,
          label: input.label,
          description: input.description,
          status: input.status,
          title: input.title,
        },
      ],
      details: {
        [input.sessionID]: {
          commits: input.commits,
        },
      },
      permissions: [],
      forms: [],
    },
  })
}

function wait(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    if (!signal) {
      setTimeout(resolve, ms)
      return
    }

    if (signal.aborted) {
      resolve()
      return
    }

    const done = () => {
      clearTimeout(timer)
      signal.removeEventListener("abort", done)
      resolve()
    }

    const timer = setTimeout(() => {
      signal.removeEventListener("abort", done)
      resolve()
    }, ms)

    signal.addEventListener("abort", done, { once: true })
  })
}

function split(text: string): string[] {
  if (text.l"#;
