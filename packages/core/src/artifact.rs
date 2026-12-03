//! Rust counterpart of the TypeScript module `romacode/packages/core/src/artifact.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { randomUUID } from "node:crypto"
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { lookup } from "mime-types"
//   import {
//   import type { SessionID } from "@romacode/schema/session-id"
//   import { Global } from "@romacode/util/global"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Clock, Context, Effect, Layer, Option, Schema } from "effect"
//   import { Bus } from "./bus.js"
//   import { Flag } from "./flag.js"
//   import { KV } from "./kv.js"
//   import { Location } from "./location.js"
//   import { Mime } from "./mime.js"
//   import { Session } from "./session.js"
//   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const LocalProviderID_SOURCE: &str = r#"ProviderID.make("local")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderCreateInput {
    pub id: ID,
    pub title: String,
    pub entry: String,
    pub files: String /* Readonly<Record<string, Uint8Array>> */,
    pub sessionID: Option<SessionID>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderUpdateInput {
    pub title: String,
    pub entry: String,
    pub files: String /* Readonly<Record<string, Uint8Array>> */,
    pub sessionID: Option<SessionID>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderResult {
    pub url: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderImplementation {
    pub id: ProviderID,
    pub name: String,
    pub capabilities: Vec<String /* readonly Capability */>,
    pub prompt: String,
    pub create: String /* (input: ProviderCreateInput) => Effect.Effect<ProviderResult, unknown> */,
    pub read: String /* (id: ID) => Effect.Effect<Readonly<Record<string, Uint8Array>>, unknown> */,
    pub update: String /* (id: ID, input: ProviderUpdateInput) => Effect.Effect<ProviderResult, unknown> */,
    pub delete: String /* (id: ID) => Effect.Effect<void, unknown> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalFile {
    pub bytes: Vec<u8>,
    pub mime: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderPrompts {
    pub defaultProvider: String /* { */,
    pub id: ProviderID,
    pub name: String,
    pub capabilities: Vec<String /* readonly Capability */>,
    pub prompt: String,
    pub others: String /* readonly { */,
}
#[derive(Debug, Clone, Default)]
pub struct DisabledError {
}

impl DisabledError {
}
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct FileMissingError {
}

impl FileMissingError {
}
#[derive(Debug, Clone, Default)]
pub struct ProviderNotFoundError {
}

impl ProviderNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidError {
}

impl InvalidError {
}
#[derive(Debug, Clone, Default)]
pub struct ProviderError {
}

impl ProviderError {
}
pub type Error = String /* | DisabledError
  | NotFoundError
  | FileMissingError
  | ProviderNotFoundError
  | InvalidError
  | ProviderError
  | Session.NotFoundError */; // original: type Error = | DisabledError
  | NotFoundError
  | FileMissingError
  | ProviderNotFoundError
  | InvalidError
  | ProviderError
  | Session.NotFoundError
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Editor {
    pub add: String /* (provider: ProviderImplementation) => void */,
    pub remove: String /* (id: ProviderID) => void */,
    pub default: String /* { */,
    pub get: String /* () => ProviderID */,
    pub set: String /* (providerID: ProviderID | undefined) => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub enabled: String /* () => Effect.Effect<boolean> */,
    pub providers: String /* () => Effect.Effect<readonly Provider[], DisabledError> */,
    pub prompts: String /* () => Effect.Effect<ProviderPrompts> */,
    pub list: String /* (filter?: { */,
    pub sessionID: Option<SessionID>,
    pub provider: Option<ProviderID>,
    pub create: String /* (input: CreateInput) => Effect.Effect<Info, Error> */,
    pub get: String /* (id: ID) => Effect.Effect<Content, DisabledError | NotFoundError | ProviderNotFoundError | ProviderError> */,
    pub info: String /* (id: ID) => Effect.Effect<Info, DisabledError | NotFoundError> */,
    pub update: String /* (id: ID, input: UpdateInput) => Effect.Effect<Info, Error> */,
    pub remove: String /* (id: ID) => Effect.Effect<void, DisabledError | NotFoundError | ProviderError> */,
    pub readLocalFile: String /* ( */,
    pub id: String /* ID, */,
    pub subpath: Option<String /* string, */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const locate_SOURCE: &str = r#"(kv: KV.Interface, id: ID) =>
  kv.get(ItemPrefix + id).pipe(
    Effect.map((stored) => {
      if (stored === undefined) return undefined
      const decoded = decodeStoredRecord(stored)
      return Option.isSome(decoded) ? decoded.value.directory : undefined
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Bus.node, Flag.node, Global.node, KV.node, Location.node, Session.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { Capability, Content, CreateInput, Event, ID, Info, Provider, ProviderID, UpdateInput }

const ItemPrefix = "artifact:item:"













) {
  override get message() {
    return "Artifacts are disabled; set experimental.artifacts in config"
  }
}

) {
  override get message() {
    return `Artifact not found: ${this.artifactID}`
  }
}

) {
  override get message() {
    return `Artifact file not found: ${this.path}`
  }
}

,
) {
  override get message() {
    return `Artifact provider not found: ${this.providerID}`
  }
}

) {
  override get message() {
    return this.reason
  }
}

) {
  override get message() {
    return this.cause instanceof Error && this.cause.message
      ? `Artifact provider ${this.providerID} failed: ${this.cause.message}`
      : `Artifact provider ${this.providerID} failed`
  }
}

type Data = {
  readonly providers: Map<ProviderID, ProviderImplementation>
  selection?: ProviderID
}





const StoredRecord = Schema.Struct({
  info: Info,
  directory: Schema.String,
  projectID: Schema.String,
})
type StoredRecord = typeof StoredRecord.Type

const decodeStoredRecord = Schema.decodeUnknownOption(StoredRecord)
const encodeStoredRecord = Schema.encodeSync(StoredRecord)
const encoder = new TextEncoder()

/** Resolves the stored directory of an artifact for HTTP routes without an explicit location query. */
const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    const flags = yield* Flag.Service
    const global = yield* Global.Service
    const kv = yield* KV.Service
    const location = yield* Location.Service
    const sessions = yield* Session.Service

    const rootDir = path.join(global.data, "artifacts")
    const itemDir = (id: ID) => path.join(rootDir, id)
    const requireRecord = (id: ID) =>
      loadProjectRecord(kv, id, location.project.id).pipe(
        Effect.flatMap((existing) =>
          existing ? Effect.succeed(existing) : Effect.fail(new NotFoundError({ artifactID: id })),
        ),
      )

    const localProvider: ProviderImplementation = {
      id: LocalProviderID,
      name: "Local",
      capabilities: ["static"],
      prompt:
        "Artifacts are served as HTML by this Romacode server. Only people who can reach this server can open them.",
      create: (input) =>
        replaceDirectoryFiles(itemDir(input.id), input.files).pipe(Effect.as({ url: viewURL(input.id) })),
      read: (id) => readDirectoryFiles(itemDir(id)),
      update: (id, input) => replaceDirectoryFiles(itemDir(id), input.files).pipe(Effect.as({ url: viewURL(id) })),
      delete: (id) => Effect.promise(() => fs.rm(itemDir(id), { recursive: true, force: true })),
    }

    const snapshotProviders = (data: Data) =>
      Array.from(data.providers.values(), (provider) => ({
        id: provider.id,
        name: provider.name,
        capabilities: provider.capabilities,
        selection: data.selection,
      })).toSorted((a, b) => a.id.localeCompare(b.id))

    const state = State.create<Data, Editor>({
      initial: () => ({
        providers: new Map([[LocalProviderID, localProvider]]),
      }),
      editor: (draft) => ({
        add: (provider) => {
          draft.providers.set(provider.id, provider)
        },
        remove: (id) => {
          if (id === LocalProviderID) return
          draft.providers.delete(id)
          if (draft.selection === id) draft.selection = undefined
        },
        default: {
          get: () => draft.selection,
          set: (providerID) => {
            draft.selection = providerID
          },
        },
      }),
      notify: State.changes(snapshotProviders, () => bus.publish(Event.Updated, {}).pipe(Effect.asVoid)),
    })

    const isEnabled = Effect.fn("Artifact.enabled")(() => flags.enabled("artifacts"))

    const requireEnabled = () =>
      isEnabled().pipe(Effect.flatMap((on) => (on ? Effect.void : Effect.fail(new DisabledError()))))

    const activeDefaultID = () => {
      const data = state.get()
      return data.selection && data.providers.has(data.selection) ? data.selection : LocalProviderID
    }

    const resolveProvider = (requested?: ProviderID) => {
      const data = state.get()
      const target = requested ?? activeDefaultID()
      const found = data.providers.get(target)
      return found ? Effect.succeed(found) : Effect.fail(new ProviderNotFoundError({ providerID: target }))
    }

    const checkSession = (sessionID?: SessionID) =>
      sessionID === undefined ? Effect.void : sessions.get(sessionID).pipe(Effect.asVoid)

    return Service.of({
      transform: state.transform,
      reload: state.reload,
      enabled: isEnabled,
      providers: Effect.fn("Artifact.providers")(function* () {
        yield* requireEnabled()
        const defaultID = activeDefaultID()
        return Array.from(state.get().providers.values(), (provider) =>
          Provider.make({
            id: provider.id,
            name: provider.name,
            capabilities: [...provider.capabilities],
            default: provider.id === defaultID,
          }),
        ).toSorted((a, b) => Number(b.default) - Number(a.default) || a.name.localeCompare(b.name))
      }),
      prompts: Effect.fn("Artifact.prompts")(function* () {
        const defaultID = activeDefaultID()
        const defaultProvider = state.get().providers.get(defaultID) ?? localProvider
        const others = Array.from(state.get().providers.values())
          .filter((item) => item.id !== defaultProvider.id)
          .toSorted((a, b) => a.name.localeCompare(b.name))
          .map((item) => ({ id: item.id, name: item.name, capabilities: item.capabilities }))
        return {
          defaultProvider: {
            id: defaultProvider.id,
            name: defaultProvider.name,
            capabilities: defaultProvider.capabilities,
            prompt: defaultProvider.prompt,
          },
          others,
        }
      }),
      list: Effect.fn("Artifact.list")(function* (fi"#;
