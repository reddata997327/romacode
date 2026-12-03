//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/runtime.queue.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { Locale } from "../util/locale"
//   import { isCompactCommand, isExitCommand, isNewCommand } from "./prompt.shared"
//   import type { FooterApi, FooterEvent, RunDelivery, RunPrompt } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueInput {
    pub footer: FooterApi,
    pub initialInput: Option<String>,
    pub trace: Option<Trace>,
    pub onSend: Option<String /* (prompt: RunPrompt, emittedUser: boolean) => void */>,
    pub onAdmissionError: Option<String /* (prompt: RunPrompt, error: unknown) => void | Promise<void> */>,
    pub onNewSession: Option<String /* () => void | Promise<void> */>,
    pub onCompact: Option<String /* () => void | Promise<void> */>,
    pub admit: String /* (prompt: RunPrompt, delivery: RunDelivery, signal: AbortSignal) => Promise<void> */,
    pub settle: String /* () => Promise<void> */,
    pub run: String /* (prompt: RunPrompt, signal: AbortSignal, admitted: () => void) => Promise<void> */,
}
// Original TypeScript signature (async in the original, returns Promise<void>).
pub fn runPromptQueue(_input: QueueInput) {
    // const stop = Promise.withResolvers<{ type: "closed" }>()
    //   const done = Promise.withResolvers<void>()
    //   const state: State = {
    //     queue: [],
    //     closed: input.footer.isClosed,
    //   }
    //   let draining: Promise<void> | undefined
    //   let admissions = Promise.resolve()
    //   let admissionVersion = 0
    //   const admissionController = new AbortController()
    //
    //   const emit = (next: FooterEvent, row: Record<string, unknown>) => {
    //     input.trace?.write("ui.patch", row)
    //     input.footer.event(next)
    //   }
    //
    //   const finish = () => {
    //     if (!state.closed || draining) {
    //       return
    //     }
    //
    //     done.resolve()
    //   }
    //
    //   const close = () => {
    //     if (state.closed) {
    //       return
    //     }
    //
    //     state.closed = true
    //     state.queue.length = 0
    //     // Ordinary turn signals map to session.interrupt; exiting should only detach the TUI.
    //     if (state.active?.mode === "shell") state.ctrl?.abort()
    //     admissionController.abort()
    //     stop.resolve({ type: "closed" })
    //     finish()
    //   }
    //
    //   const drain = () => {
    //     if (draining || state.closed || state.queue.length === 0) {
    //       return
    //     }
    //
    //     draining = (async () => {
    //       try {
    //         while (!state.closed && state.queue.length > 0) {
    //           const prompt = state.queue.shift()!
    //
    //           if (prompt.mode !== "shell" && isNewCommand(prompt.text)) {
    //             if (!input.onNewSession) {
    //               emit(
    //                 {
    //                   type: "stream.patch",
    //                   patch: {
    //                     status: "new sessions unavailable",
    //                   },
    //                 },
    //                 {
    //                   status: "new sessions unavailable",
    //                 },
    // // ... (truncated 213 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Serial prompt queue for direct interactive mode.
//
// Prompts arrive from the footer (user types and hits enter) and local
// operations drain one at a time. Ordinary prompts submitted during an active
// ordinary turn are admitted immediately to the server's durable queue.
//
// The queue also handles local session commands, empty-prompt rejection,
// and tracks per-turn wall-clock duration for the footer status line.
//
// Resolves when the footer closes and all in-flight work finishes.




type Trace = {
  write(type: string, data?: unknown): void
}

type State = {
  queue: RunPrompt[]
  active?: RunPrompt
  admission?: Promise<void>
  ctrl?: AbortController
  closed: boolean
}

// Runs the prompt queue until the footer closes.
//
// Subscribes to footer prompt events and drains operations through input.run().
// Ordinary prompts submitted during an ordinary active turn are admitted as
// durable queued work instead of remaining editable process-local state."#;
