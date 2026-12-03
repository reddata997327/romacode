//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/service.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeClient } from "@romacode/client/effect"
//   import { Project } from "@romacode/schema/project"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Session } from "@romacode/schema/session"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { DateTime, Effect, Ref, Schema } from "effect"
//   import { withTimestampedFallback } from "@romacode/util/session-title-fallback"
//   import type {
//   import { ROMACODE_VERSION } from "../version"
//   import { ACPCapabilities, type Capabilities } from "./capabilities"
//   import type { ACPCatalog } from "./catalog"
//   import { ACPChild } from "./child"
//   import { ACPClient } from "./client"
//   import { configOptions, resolveChange } from "./config-option"
//   import type { ACPConnection } from "./connection"
//   import { ACPDirectories } from "./directories"
//   import { ACPError } from "./error"
//   import { ACPReplay } from "./replay"
//   import type { ACPSessions, Attached, SupportedMcpServer } from "./sessions"
//   import type { ACPTurn } from "./turn"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub initialize: String /* (input: InitializeRequest) => Effect.Effect<InitializeResponse> */,
    pub newSession: String /* (input: NewSessionRequest) => Effect.Effect<NewSessionResponse, ACPError.Failure> */,
    pub loadSession: String /* (input: LoadSessionRequest) => Effect.Effect<LoadSessionResponse, ACPError.Failure> */,
    pub listSessions: String /* (input: ListSessionsRequest) => Effect.Effect<ListSessionsResponse, ACPError.Failure> */,
    pub deleteSession: String /* (input: DeleteSessionRequest) => Effect.Effect<DeleteSessionResponse, ACPError.Failure> */,
    pub resumeSession: String /* (input: ResumeSessionRequest) => Effect.Effect<ResumeSessionResponse, ACPError.Failure> */,
    pub closeSession: String /* (input: CloseSessionRequest) => Effect.Effect<CloseSessionResponse, ACPError.Failure> */,
    pub forkSession: String /* (input: ForkSessionRequest) => Effect.Effect<ForkSessionResponse, ACPError.Failure> */,
    pub setSessionConfigOption: String /* ( */,
    pub input: String /* SetSessionConfigOptionRequest, */,
    pub setSessionMode: String /* (input: SetSessionModeRequest) => Effect.Effect<SetSessionModeResponse, ACPError.Failure> */,
    pub prompt: String /* (input: PromptRequest, signal: AbortSignal) => Effect.Effect<PromptResponse, ACPError.Failure> */,
    pub steer: String /* (input: ACPTurn.SteeringRequest) => Effect.Effect<ACPTurn.SteeringResponse, ACPError.Failure> */,
    pub cancel: String /* (input: CancelNotification) => Effect.Effect<void> */,
}
// Original TypeScript signature (returns Interface).
pub fn make(_input______readonly_client__RomacodeClient___readonly_connection__ACPConnection_Interface___readonly_catalog__ACPCatalog_Interface___readonly_sessions__ACPSessions_Interface___readonly_capabilities__Ref_Ref_Capabilities____readonly_turn__ACPTurn_Interface__: String) {
    // const currentOptions = Effect.fnUntraced(function* (attached: Attached) {
    //     return configOptions(yield* input.catalog.get(attached.cwd), yield* Ref.get(attached.selection))
    //   })
    //
    //   const withReload = <A>(attached: Attached, attempt: Effect.Effect<A, ACPError.Failure>) => {
    //     const retry = () => input.catalog.reload(attached.cwd).pipe(Effect.andThen(attempt))
    //     return attempt.pipe(
    //       Effect.catchTags({ ACPInvalidModelError: retry, ACPInvalidModeError: retry, ACPInvalidEffortError: retry }),
    //     )
    //   }
    //
    //   const select = Effect.fnUntraced(function* (attached: Attached, configId: string, value: string) {
    //     const change = yield* resolveChange(
    //       yield* input.catalog.get(attached.cwd),
    //       yield* Ref.get(attached.selection),
    //       configId,
    //       value,
    //     )
    //     yield* input.sessions.select(attached, change)
    //   })
    //
    //   const getSession = Effect.fnUntraced(function* (sessionId: string, cwd: string) {
    //     const sessionID = yield* ACPClient.decodeSessionID(sessionId)
    //     const session = yield* input.client.session.get({ sessionID }).pipe(Effect.catch(ACPClient.classify))
    //     if (FSUtil.resolve(cwd) === FSUtil.resolve(session.location.directory)) return session
    //     // A session moved into a worktree keeps the client's original cwd, which names the same project.
    //     const location = yield* input.client.location
    //       .get({ location: { directory: AbsolutePath.make(cwd) } })
    //       .pipe(Effect.catch(ACPClient.classify))
    //     if (location.project.id !== Project.ID.global && location.project.id === session.projectID) return session
    //     return yield* new ACPError.SessionDirectoryMismatchError({
    //       sessionId,
    //       cwd,
    //       directory: session.location.directory,
    //     })
    //   })
    //
    //   // Clients often open a session and close it without prompting
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const AuthMethodID = "romacode-login"



 closing removes those instead of keeping an empty session.
  const unprompted = new Set<string>()
  const discardUnprompted = Effect.fnUntraced(
    function* (sessionId: string) {
      if (!unprompted.delete(sessionId)) return
      const sessionID = yield* ACPClient.decodeSessionID(sessionId)
      // Another client of the same server may have used it.
      const messages = yield* input.client.message.list({ sessionID, limit: 1 })
      if (messages.data.length === 0) yield* input.client.session.remove({ sessionID })
    },
    Effect.catch((error) => Effect.logWarning("ACP could not remove an unused session", error)),
  )

  return {
    initialize: Effect.fnUntraced(function* (params) {
      yield* Ref.set(input.capabilities, ACPCapabilities.parse(params.clientCapabilities))
      const authMethod: AuthMethod = {
        description: "Run `romacode auth login` in the terminal",
        name: "Login with romacode",
        id: AuthMethodID,
        ...(params.clientCapabilities?.auth?.terminal ? { type: "terminal" as const, args: ["--login"] } : {}),
      }
      if (params.clientCapabilities?._meta?.["terminal-auth"] === true) {
        authMethod._meta = {
          "terminal-auth": { command: "romacode", args: ["auth", "login"], label: "Romacode Login" },
        }
      }
      return {
        protocolVersion: 1,
        agentCapabilities: {
          loadSession: true,
          mcpCapabilities: { http: true, sse: false },
          promptCapabilities: { embeddedContext: true, image: true },
          sessionCapabilities: { additionalDirectories: {}, close: {}, delete: {}, fork: {}, list: {}, resume: {} },
          _meta: { [ACPCapabilities.ChildSessionUpdates]: true },
        },
        authMethods: [authMethod],
        _meta: { steering: { supported: true } },
        agentInfo: { name: "Romacode", version: ROMACODE_VERSION },
      }
    }),
    authenticate: Effect.fnUntraced(function* (params) {
      if (params.methodId !== AuthMethodID)
        return yield* new ACPError.UnknownAuthMethodError({ methodId: params.methodId })
      return {}
    }),
    newSession: Effect.fnUntraced(function* (params) {
      const directories = yield* ACPDirectories.parse(params.cwd, params.additionalDirectories)
      const mcpServers = yield* supportedMcpServers(params.mcpServers)
      // Load first so a catalog failure leaves no session.
      yield* input.catalog.get(params.cwd)
      const created = yield* input.client.session
        .create({ location: { directory: AbsolutePath.make(params.cwd) }, ...ACPDirectories.grant(directories) })
        .pipe(Effect.catch(ACPClient.classify))
      const attachment = yield* input.sessions.attach(created, params.cwd, mcpServers)
      unprompted.add(attachment.attached.id)
      return { sessionId: attachment.attached.id, configOptions: attachment.configOptions }
    }),
    loadSession: Effect.fnUntraced(function* (params) {
      const directories = yield* ACPDirectories.parse(params.cwd, params.additionalDirectories)
      const mcpServers = yield* supportedMcpServers(params.mcpServers)
      const session = yield* getSession(params.sessionId, params.cwd)
      yield* ACPDirectories.activate(input.client, session, directories)
      const attachment = yield* input.sessions.attach(session, session.location.directory, mcpServers)
      return yield* ACPReplay.history(
        input.client,
        input.connection,
        attachment.attached,
        yield* Ref.get(input.capabilities),
      ).pipe(
        Effect.andThen(currentOptions(attachment.attached)),
        Effect.map((configOptions) => ({ configOptions })),
        Effect.onError(() => input.sessions.release(attachment.attached)),
      )
    }),
    listSessions: Effect.fnUntraced(function* (params) {
      const page = yield* input.client.session
        .list({
          ...(params.cwd !== undefined && params.cwd !== null
            ? { directory: yield* ACPDirectories.parseCwd(params.cwd) }
            : {}),
          order: "desc",
          limit: 100,
          ...(params.cursor ? { cursor: Schema.decodeSync(Session.ListCursor)(params.cursor) } : {}),
        })
        .pipe(Effect.catch(ACPClient.classify))
      return {
        sessions: page.data.map((session) => {
          const additionalDirectories = ACPDirectories.list(session)
          return {
            sessionId: session.id,
            cwd: session.location.directory,
            ...(additionalDirectories.length > 0 ? { additionalDirectories } : {}),
            title: withTimestampedFallback({
              ...session,
              time: { created: DateTime.toEpochMillis(session.time.created) },
            }),
            updatedAt: DateTime.formatIso(session.time.updated),
            ...(session.parentID
              ? {
                  _meta: {
                    [ACPChild.MetaKey]: {
                      id: session.id,
                      parentID: session.parentID,
                      ...(session.title ? { title: session.title } : {}),
                    },
                  },
                }
              : {}),
          }
        }),
        ...(page.cursor.next ? { nextCursor: page.cursor.next } : {}),
      }
    }),
    deleteSession: Effect.fnUntraced(function* (params) {
      unprompted.delete(params.sessionId)
      yield* input.turn.cancel({ sessionId: params.sessionId })
      yield* ACPClient.decodeSessionID(params.sessionId).pipe(
        Effect.flatMap((sessionID) => input.client.session.remove({ sessionID })),
        Effect.catchTag(["ACPInvalidRequestError", "SessionNotFoundError"], () => Effect.void),
        Effect.catch(ACPClient.classify),
      )
      yield* input.sessions.detach(params.sessionId)
      return {}
    }),
    resumeSession: Effect.fnUntraced(function* (params) {
      const directories = yield* ACPDirectories.parse(params.cwd, params.additionalDirectories)
      const mcpServers = yield* suppor"#;
