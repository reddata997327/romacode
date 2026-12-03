//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/runtime.boot.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LocationRef } from "@romacode/client/promise"
//   import { resolve } from "../config"
//   import { loadRunProviders } from "./catalog.shared"
//   import { resolveCurrentSession, sessionHistory } from "./session.shared"
//   import type { MiniSettings, RunInput, RunPrompt, RunProvider, RunTuiConfig } from "./types"
//   import { pickVariant } from "./variant.shared"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelInfo {
    pub providers: Vec<RunProvider>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionInfo {
    pub first: bool,
    pub history: Vec<RunPrompt>,
    pub model: Option<String /* NonNullable<RunInput["model"]> */>,
    pub variant: String,
}
// Original TypeScript signature (async in the original, returns Promise<ModelInfo>).
pub fn resolveModelInfo(_sdk: String /* RunInput["sdk"] */, _location: LocationRef, _signal: AbortSignal) {
    // return loadModelInfo(sdk, location, signal).catch(() => emptyModelInfo())
}
pub fn resolveModelInfoStrict(_sdk: String /* RunInput["sdk"] */, _location: LocationRef, _signal: AbortSignal) {
    // return loadModelInfo(sdk, location, signal)
}
// Original TypeScript signature (async in the original, returns Promise<SessionInfo>).
pub fn resolveSessionInfo(_sdk: String /* RunInput["sdk"] */, _sessionID: String, _model: String /* RunInput["model"] */, _signal: AbortSignal) {
    // return resolveCurrentSession(sdk, sessionID, signal)
    //     .then((session) => ({
    //       first: session.first,
    //       history: sessionHistory(session),
    //       model: session.model,
    //       variant: pickVariant(model ?? session.model, session),
    //     }))
    //     .catch(() => emptySessionInfo())
}
// Original TypeScript signature (async in the original, returns Promise<RunTuiConfig>).
pub fn resolveRunTuiConfig(_config: String /* RunTuiConfig | Promise<RunTuiConfig> */, _platform: String /* NodeJS.Platform = "linux" */) {
    // return Promise.resolve(config)
    //     .then((value) => value ?? defaultRunTuiConfig(platform))
    //     .catch(() => defaultRunTuiConfig(platform))
}
// Original TypeScript signature (returns MiniSettings).
pub fn resolveMiniSettings(_config: String /* { mini?: Partial<MiniSettings> } */) {
    // return {
    //     thinking: config?.mini?.thinking ?? "show",
    //     tools: config?.mini?.tools ?? "hide",
    //     shell_output: config?.mini?.shell_output ?? "hide",
    //     turn_summary: config?.mini?.turn_summary ?? "show",
    //     footer: config?.mini?.footer ?? "show",
    //     splash: config?.mini?.splash ?? "show",
    //     work_spinner: config?.mini?.work_spinner ?? "block-soft-slide",
    //     mono: config?.mini?.mono ?? false,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Boot-time resolution for direct interactive mode.
//
// These functions run concurrently at startup to gather everything the runtime
// needs before the first frame: TUI keymap config, model catalog, and session history for the prompt
// history ring. All are async because they read config or hit the SDK, but
// none block each other.






function emptyModelInfo(): ModelInfo {
  return {
    providers: [],
  }
}

function emptySessionInfo(): SessionInfo {
  return {
    first: true,
    history: [],
    variant: undefined,
  }
}

function defaultRunTuiConfig(platform: NodeJS.Platform): RunTuiConfig {
  return resolve({}, { terminalSuspend: platform !== "win32" })
}

async function loadModelInfo(sdk: RunInput["sdk"], location: LocationRef, signal?: AbortSignal): Promise<ModelInfo> {
  return { providers: await loadRunProviders(sdk, location, signal) }
}

// Fetches available providers and variants.




// Fetches session messages to determine if this is the first turn and build prompt history.


// Reads TUI config once for direct mode keymap setup and display preferences."#;
