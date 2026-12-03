//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/romacode-watches.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { Hash } from "@romacode/util/hash"
//   import { withoutParentSpan } from "@romacode/util/observability/tracing"
//   import { Clock, DateTime, Duration, Effect, Exit, Fiber, Option, Predicate, Schema, Scope, Stream } from "effect"
//   import { type HttpClient, HttpClientResponse } from "effect/http"
//   import { Socket } from "effect/socket"
//   import { ConsoleAccess } from "../../console-access.js"
//   import { WebSocketConstructor } from "../../effect/websocket-constructor.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const header: &str = "x-romacode-event-watches";
pub const LEASE_CLOSE_CODE: i64 = 4401;
pub const OVERSIZED_CLOSE_CODE: i64 = 1009;
pub const ACK_LIMIT: i64 = 1000;
pub const SETTLE_SOURCE: &str = r#"Duration.seconds(15)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_SETTLE_SOURCE: &str = r#"Duration.seconds(30)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const WINDOW_LIMIT: i64 = 5;
pub const PROMPT_LIMIT: i64 = 20;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Console {
    pub key: String,
    pub server: String,
    pub headers: String /* Effect.Effect<Record<string, string>, unknown> */,
}
pub const make_SOURCE: &str = r#"Effect.fnUntraced(function* (ctx: Context, http: HttpClient.HttpClient) {
  const scope = yield* Scope.Scope
  let current: { readonly member: Member"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const rootSession_SOURCE: &str = r#"(ctx: Context, sessionID: Session.ID): Effect.Effect<Session.ID, unknown> =>
  ctx.session
    .get({ sessionID })
    .pipe(
      Effect.flatMap((session) =>
        session.parentID === undefined ? Effect.succeed(sessionID) : rootSession(ctx, session.parentID),
      ),
    )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn shellTarget(_command: String, _shell: String /* typeof ShellOutput.Type */) {
    // if (shell.exitCode !== 0) return undefined
    //   if (/(?:^|[\s;&|(/])(?:romacode-console|@romacode\/console(?:@\S+)?)\s+artifact\s+share\b/.test(command)) {
    //     // The share's first line (`Shared <slug>: <url>`, or `Updated <slug> …`), or its `--json` output.
    //     const slugs = new Set(
    //       Array.from(
    //         shell.output.matchAll(
    //           /^(?:Shared|Updated) ([a-z0-9]+(?:-[a-z0-9]+)*)[: ]|"slug":"([a-z0-9]+(?:-[a-z0-9]+)*)"/gm,
    //         ),
    //         (match) => match[1] ?? match[2],
    //       ),
    //     )
    //     return slugs.size === 1 ? { _tag: "ArtifactComments" as const, artifact: [...slugs][0] } : undefined
    //   }
    //   if (/(?:^|[\s;&|(])gh\s+pr\s+create\b/.test(command)) {
    //     const urls = new Set(
    //       Array.from(shell.output.matchAll(/https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/pull\/\d+/g), (match) => match[0]),
    //     )
    //     return urls.size === 1 ? [...urls][0] : undefined
    //   }
    //   if (!/(?:^|[\s;&|(])git\s+(?:-C\s+\S+\s+)?push\b/.test(command)) return undefined
    //   // Git doesn't print the full SHA a commit watch needs, so the push watches its branch.
    //   const remotes = Array.from(
    //     shell.output.matchAll(
    //       /^To (?:https:\/\/github\.com\/|(?:ssh:\/\/)?(?:git@)?github\.com[:/])([\w.-]+\/[\w.-]+?)(?:\.git)?\/?$/gm,
    //     ),
    //   )
    //   const branches = Array.from(
    //     shell.output.matchAll(/^\s*[+*]?\s*(?:[0-9a-f]+\.\.\.?[0-9a-f]+|\[new branch\])\s+\S+\s+->\s+(\S+)/gm),
    //   )
    //   const repo = remotes[0]?.[1]
    //   const branch = branches[0]?.[1]
    //   if (remotes.length !== 1 || branches.length !== 1 || !repo || !branch) return undefined
    //   return { _tag: "GitHubBranch", repo: repo.toLowerCase(), branch }
    // }
    //
    // /** What a watch follows, for the agent: a Slack or GitHub key as it reads, another server's event type by name. * /
    // function label(watch: Watch) {
    //   if (!watch.routingKey.startsWith("mcp:") || watch.serverSlug === undefined || watch.eventType === undefined)
    //     return watch.routingKey
    //   return `${watch.serverSlug} ${watch.eventType} ${JSON.stringify(watch.arguments ?? {})}`
    // }
    //
    // // An MCP server's own event is titled by Console with the server's name and the event type's.
    // function title(event: WatchEvent) {
    //   return event.kind === "event" ? place(event) : `${place(event)} on ${sourceName(event.source)}`
    // }
    //
    // function sourceName(source: string) {
    //   if (source === "slack") return "Slack"
    //   if (source === "github") return "GitHub"
    //   return line(source)
    // }
    //
    // /** The target's label, such as `owner/repo#12` or `#channel thread`. * /
    // function place(event: WatchEvent) {
    //   return line(event.title)
    // }
    //
    // /** Console's fields as one line: control characters would let a crafted label start lines of its own. * /
    // function line(text: string) {
    // // ... (truncated 65 lines)
}
pub fn fence(_text: String) {
    // const ticks = "`".repeat(Math.max(3, ...Array.from(text.matchAll(/`+/g), (match) => match[0].length + 1)))
    //   return `${ticks}text\n${text}\n${ticks}`
    // }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The `GET /api/v2/config` response header Console sends while the workspace has event watches. */
/**
 * The close code Console ends each socket's lease with, after 9.5 minutes or at the sign-in's expiry if sooner. The
 * client reconnects at once, without backoff, through the same authenticated upgrade.
 */
/** The close code for a client message Console found too long; the client logs it and reconnects with backoff. */
/** A socket silent for longer than Console's longest lease has died unnoticed, such as across a laptop's sleep. */
const SILENCE = Duration.minutes(11)
/** The most event IDs Console takes in one acknowledgement, each at most 128 characters. */
/** How long a poll waits for events, in seconds; Console's maximum. */
const POLL_WAIT = 25
/** How long the client polls before it tries the WebSocket again. */
const POLL_RETRY_WEBSOCKET = Duration.minutes(10)
/**
 * How long a session's status changes wait for another before they wake it, and the longest the first one waits. A
 * merge's checks, its merge and the runs it starts arrive seconds apart, often while the agent checks them itself.
 */
/** Wakes in 10 minutes, and since the user's last prompt, before updates wait for a person, so agents can't loop. */
/** What the agent reads with the last update that wakes it before the limits, and with each one held. */
const PAUSED =
  "Further updates won't wake this session until the user's next prompt. If you're waiting on one, tell the user."
// The stored wakes since the prompt and their times; a count stored before the window reads as none.
const decodeWakes = Schema.decodeUnknownOption(
  Schema.Struct({ count: Schema.Number, at: Schema.Array(Schema.Number), last: Schema.optional(Schema.Number) }),
)
const DELETED_RETENTION = Duration.hours(72)
const namespace = "console_watch"

/** One Console workspace's sign-in, as the plugin resolved it. `key` names the workspace. */


const Watch = Schema.Struct({
  id: Schema.String,
  sessionID: Schema.String,
  routingKey: Schema.String,
  mode: Schema.String,
  expiresAt: Schema.String,
  // The server and event type it follows; Consoles before event types don't send them.
  serverSlug: Schema.optional(Schema.String),
  eventType: Schema.optional(Schema.String),
  arguments: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
})
type Watch = typeof Watch.Type
const WatchList = Schema.Struct({ watches: Schema.Array(Watch) })
/** One event type the member can watch on one of the workspace's servers, read leniently. */
const EventType = Schema.Struct({
  server: Schema.String,
  name: Schema.String,
  description: Schema.optional(Schema.String),
  inputSchema: Schema.Record(Schema.String, Schema.Unknown),
})
const EventTypeList = Schema.Struct({ types: Schema.Array(EventType) })
/** The most of an event type's description `events` shows. */
const MAX_DESCRIPTION = 300
/** The longest watch Console makes, 14 days, in minutes. */
const MAX_MINUTES = 14 * 24 * 60
const WatchEvent = Schema.Struct({
  id: Schema.String,
  watchID: Schema.String,
  sessionID: Schema.String,
  source: Schema.String,
  kind: Schema.String,
  // `self` marks what the watching member wrote themselves; Consoles that don't send it mean someone else.
  actor: Schema.Struct({ login: Schema.String, bot: Schema.Boolean, self: Schema.optional(Schema.Boolean) }),
  title: Schema.String,
  body: Schema.String,
  url: Schema.String,
  status: Schema.NullOr(Schema.String),
})
type WatchEvent = typeof WatchEvent.Type
// Snapshots may arrive over several frames; each frame is handled on its own, like a live batch.
const ServerMessage = Schema.Struct({ type: Schema.Literals(["snapshot", "events"]), events: Schema.Array(WatchEvent) })
const decodeServerMessage = Schema.decodeUnknownOption(Schema.fromJsonString(ServerMessage))
// The cursor is opaque: it is sent back exactly as it came. Each answer holds at most 200 events.
const Poll = Schema.Struct({ cursor: Schema.String, events: Schema.Array(WatchEvent) })
const Problem = Schema.Struct({ message: Schema.optional(Schema.String), limit: Schema.optional(Schema.Number) })
const ShellInput = Schema.Struct({ command: Schema.String })
const ShellOutput = Schema.Struct({ exitCode: Schema.NullOr(Schema.Number), output: Schema.String })

interface Member {
  console: Console
  readonly http: HttpClient.HttpClient
  readonly deliver: (events: ReadonlyArray<WatchEvent>) => Effect.Effect<ReadonlyArray<string>>
}

interface Hub {
  readonly members: Member[]
  fiber?: Fiber.Fiber<void>
}

// Every Location the Romacode server loads runs this plugin; they share one connection per Console workspace.
const hubs = new Map<string, Hub>()

/**
 * Event watches for one Location: while `sync` is given a Console, the `console_watch` tools, the shared event
 * connection that wakes watching sessions, and the hooks that keep watches tidy. Given none, there is nothing.
 */
 readonly lease: Scope.Closeable } | undefined
  const streakKey = (sessionID: string) => `watch-streak:${sessionID}`
  const deletedKey = (sessionID: string) => `watch-deleted:${sessionID}`
  const unattendedKey = (watchID: string) => `watch-unattended:${watchID}`

  const wake = Effect.fnUntraced(function* (member: Member, sessionID: Session.ID, events: ReadonlyArray<WatchEvent>) {
    const ids = events.map((event) => event.id)
    const session = yield* ctx.session.get({ sessionID }).pipe(
      Effect.map(Option.some),
      Effect.catchIf(Predicate.isTagged("Session.NotFoundError"), () => Effect.succeed(Option.none())),
    )
    if (Option.isNone(session)) {
      // A session that never lived here belongs to the member's other machine, which acknowledges its events.
      if ((yield* ctx.storage.get(deletedKey(sessionID))) === undefined) return []
      yield* cancelSession(member, sessionID).pipe(Effect.ignore)
      return ids
    }
    const now = yield* Clock.currentTimeMillis
    // The member's own words count from zero, as a prompt does, and so does a"#;
