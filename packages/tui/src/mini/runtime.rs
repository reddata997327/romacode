//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import type { LocationRef } from "@romacode/client/promise"
//   import type { Config } from "../config"
//   import { newSessionLocation } from "../config/new-session-location"
//   import { errorMessage } from "../util/error"
//   import { loadRunAgents, loadRunCommands, loadRunReferences } from "./catalog.shared"
//   import {
//   import { createRuntimeLifecycle } from "./runtime.lifecycle"
//   import { cycleVariant, formatModelLabel, resolveVariant } from "./variant.shared"
//   import { verbosityPreset } from "./verbosity"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunDeferredInput {
    pub host: MiniHost,
    pub sdk: String /* RunInput["sdk"] */,
    pub reconnect: Option<Reconnect>,
    pub directory: String,
    pub target: String /* (sdk: RunInput["sdk"], signal: AbortSignal) => Promise<ResolvedSession> */,
    pub createSession: Option<CreateSession>,
    pub agent: String /* RunInput["agent"] */,
    pub model: String /* RunInput["model"] */,
    pub variant: String /* RunInput["variant"] */,
    pub files: String /* RunInput["files"] */,
    pub initialInput: Option<String>,
    pub replay: Option<bool>,
    pub demo: Option<String /* RunInput["demo"] */>,
    pub tuiConfig: Option<String /* RunTuiConfig | Promise<RunTuiConfig> */>,
    pub config: Option<String /* Pick<Config.Interface, "update"> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunRuntimeDeps {
    pub createRuntimeLifecycle: Option<String /* typeof createRuntimeLifecycle */>,
    pub streamTransport: Option<StreamTransportModule>,
}
// Original TypeScript signature (async in the original, returns Promise<void>).
pub fn runInteractiveDeferredMode(_input: RunDeferredInput, _deps: RunRuntimeDeps) {
    // const sdk = input.sdk
    //
    //   return runInteractiveRuntime(
    //     {
    //       host: input.host,
    //       directory: input.directory,
    //       files: input.files,
    //       initialInput: input.initialInput,
    //       replay: input.replay,
    //       replayLimit: input.replayLimit,
    //       demo: input.demo,
    //       tuiConfig: input.tuiConfig,
    //       config: input.config,
    //       reconnect: input.reconnect,
    //       resolveSession: input.target,
    //       createSession: input.createSession,
    //       boot: async () => {
    //         return {
    //           sdk,
    //           location: { directory: input.directory },
    //           agent: input.agent,
    //           model: input.model,
    //           variant: input.variant,
    //         }
    //       },
    //     },
    //     deps,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Top-level orchestrator for `romacode mini`.
//
// Wires the boot sequence, lifecycle (renderer + footer), stream transport,
// and prompt queue together into a single session loop. The frontend paints
// before resolving its Session, then:
//   1. resolves TUI config, model info, and session history,
//   2. creates the split-footer lifecycle (renderer + RunFooter),
//   3. starts the stream transport (SDK event subscription), lazily for fresh
//      local sessions,
//   4. runs the prompt queue until the footer closes.











type BootContext = Pick<RunInput, "sdk" | "agent" | "model" | "variant"> & {
  location: LocationRef
}

type CreateSessionInput = {
  location: LocationRef
  agent: string | undefined
  model: RunInput["model"]
  variant: string | undefined
}

type CreateSession = (sdk: RunInput["sdk"], input: CreateSessionInput, signal?: AbortSignal) => Promise<ResolvedSession>
type Reconnect = (signal: AbortSignal) => Promise<RunInput["sdk"]>

type RunRuntimeInput = {
  host: MiniHost
  directory: string
  boot: () => Promise<BootContext>
  resolveSession: (sdk: RunInput["sdk"], signal: AbortSignal) => Promise<ResolvedSession>
  createSession?: CreateSession
  reconnect?: Reconnect
  files: RunInput["files"]
  initialInput?: string
  replay?: boolean
  replayLimit?: number
  demo?: RunInput["demo"]
  tuiConfig?: RunTuiConfig | Promise<RunTuiConfig>
  config?: Pick<Config.Interface, "update">
}

type StreamTransportModule = Pick<
  Awaited<typeof import("./stream-v2.transport")>,
  "createSessionTransport" | "formatUnknownError"
>

type StreamState = {
  mod: StreamTransportModule
  handle: Awaited<ReturnType<StreamTransportModule["createSessionTransport"]>>
}

type RunDemo = ReturnType<(typeof import("./demo"))["createRunDemo"]>

type ResolvedSession = {
  sdk?: RunInput["sdk"]
  sessionID: string
  sessionTitle?: string
  location: RunInput["location"]
  model: RunInput["model"]
  variant: string | undefined
  agent?: string | undefined
  resume?: boolean
}

type RuntimeState = {
  sdk: RunInput["sdk"]
  shown: boolean
  model: RunInput["model"]
  defaultModel: RunInput["model"]
  providers: RunProvider[]
  variants: string[]
  activeVariant: string | undefined
  sessionID: string
  history: RunPrompt[]
  localRows: LocalReplayRow[]
  sessionTitle?: string
  agent: string | undefined
  location: LocationRef
  switching?: Promise<void>
  demo?: RunDemo
  selectSubagent?: (sessionID: string | undefined) => void
  session?: Promise<void>
  stream?: Promise<StreamState>
}

type ClientAttempt = {
  sdk: RunInput["sdk"]
  generation: number
  signal: AbortSignal
}

function variantsFor(providers: RunProvider[], model: RunInput["model"]) {
  if (!model) {
    return []
  }

  return Object.keys(providers.find((item) => item.id === model.providerID)?.models?.[model.modelID]?.variants ?? {})
}

function formRequestOptions(location: LocationRef | undefined) {
  if (!location) return
  return {
    headers: {
      "x-romacode-directory": encodeURIComponent(location.directory),
    },
  }
}

function formAlreadySettled(error: unknown) {
  return !!error && typeof error === "object" && "_tag" in error && error._tag === "FormAlreadySettledError"
}

const RESIZE_DELAY = 250
const LOCAL_REPLAY_ROW_LIMIT = 100

function abortable<A>(task: Promise<A>, signal: AbortSignal): Promise<A | undefined> {
  if (signal.aborted) return Promise.resolve(undefined)
  return new Promise((resolve) => {
    const abort = () => {
      signal.removeEventListener("abort", abort)
      resolve(undefined)
    }
    signal.addEventListener("abort", abort, { once: true })
    void task.then(
      (value) => {
        signal.removeEventListener("abort", abort)
        resolve(value)
      },
      () => {
        signal.removeEventListener("abort", abort)
        resolve(undefined)
      },
    )
  })
}

// Core runtime loop. Boot resolves the SDK context, then we set up the
// lifecycle (renderer + footer), wire the stream transport for SDK events,
// and feed prompts through the queue until the user exits.
//
// Files only attach on the first prompt turn -- after that, includeFiles
// flips to false so subsequent turns don't re-send attachments.
async function runInteractiveRuntime(input: RunRuntimeInput, deps: RunRuntimeDeps = {}): Promise<void> {
  const start = input.host.startup.now()
  const log = input.host.diagnostics.trace
  const config = input.config
  const configState: { current: MiniSettings } = { current: resolveMiniSettings() }
  const tuiConfigTask = resolveRunTuiConfig(input.tuiConfig, input.host.platform).then((tuiConfig) => {
    configState.current = resolveMiniSettings(tuiConfig)
    return tuiConfig
  })
  const ctx = await input.boot()
  const runtimeController = new AbortController()
  const session = {
    first: true,
    history: [] as RunPrompt[],
    model: undefined as RunInput["model"],
    variant: undefined as string | undefined,
  }
  const savedVariant = await input.host.preferences.resolveVariant(ctx.model)
  const state: RuntimeState = {
    sdk: ctx.sdk,
    shown: !session.first,
    model: ctx.model ?? session.model,
    defaultModel: undefined,
    providers: [],
    variants: [],
    activeVariant: resolveVariant(ctx.variant, session.variant, savedVariant, []),
    sessionID: "",
    history: [...session.history],
    localRows: [],
    agent: ctx.agent,
    location: ctx.location,
  }
  const settleForm = async (sessionID: string, formID: string) => {
    if (!state.stream) return
    const stream = await state.stream
    stream.handle.settleForm?.(sessionID, formID)
  }
  const shell = await (deps.createRuntimeLifecycle ?? createRuntimeLifecycle)({
    host: input.host,
    getDirectory: () => state.location.directory,
    findFiles: (query) =>
      state.sdk.file
        .find({
          query,
          type: "file",
          location: { directory: state.location.directory },
        })
        .then((result) => result.data.map((file) => file.path))
        ."#;
