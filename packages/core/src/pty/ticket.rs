//! Rust counterpart of the TypeScript module `romacode/packages/core/src/pty/ticket.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Workspace } from "@romacode/schema/workspace"
//   import { PtyTicket } from "@romacode/schema/pty-ticket"
//   import type { Pty } from "@romacode/schema/pty"
//   import { Cache, Context, Duration, Effect, Layer } from "effect"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ConnectToken_SOURCE: &str = r#"PtyTicket.ConnectToken"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Target = String /* | { readonly ptyID: Pty.ID */; // original: type Target = | { readonly ptyID: Pty.ID
pub type Scope = String /* Target & {
  readonly directory?: string
  readonly workspaceID?: Workspace.ID
} */; // original: type Scope = Target & {
  readonly directory?: string
  readonly workspaceID?: Workspace.ID
}
pub type Interface = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const make_SOURCE: &str = r#"(ttl: Duration.Input = DEFAULT_TTL) =>
  Effect.gen(function* () {
    const cache = yield* Cache.make<string, Stored>({ capacity: CAPACITY, lookup: noLookup, timeToLive: ttl })
    const expiresIn = Math.max(1, Math.round(Duration.toSeconds(Duration.fromInputUnsafe(ttl))))
    return Service.of({
      issue: Effect.fn("PtyTicket.issue")(function* (input) {
        const ticket = crypto.randomUUID()
        yield* Cache.set(cache, ticket, stored(input))
        return { ticket, expires_in: expiresIn }
      }),
      consume: Effect.fn("PtyTicket.consume")(function* (input) {
        return yield* Cache.invalidateWhen(cache, input.ticket, (record) => matches(record, stored(input)))
      }),
    })
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer: layer, deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DEFAULT_TTL = Duration.seconds(60)
const CAPACITY = 10_000

// A ticket authorizes one upgrade to one target: a PTY, or a client MCP connection by client name.
 readonly mcpClient?: never }
  | { readonly mcpClient: string; readonly ptyID?: never }

type Stored = {
  readonly target: string
  readonly directory?: string
  readonly workspaceID?: Workspace.ID
}





function stored(scope: Scope): Stored {
  return {
    target: scope.ptyID !== undefined ? `pty:${scope.ptyID}` : `mcp:${scope.mcpClient}`,
    directory: scope.directory,
    workspaceID: scope.workspaceID,
  }
}

function matches(record: Stored, input: Stored) {
  return (
    record.target === input.target && record.directory === input.directory && record.workspaceID === input.workspaceID
  )
}

// Tickets are inserted via Cache.set and removed atomically via invalidateWhen. The lookup is
// never invoked; it dies if it ever is, which would signal a misuse of the Service interface.
const noLookup = () => Effect.die(new Error("PtyTicket cache must be used via set/invalidateWhen, never get"))

// Visible for tests so the TTL can be shortened. Production uses `layer` with the default TTL.
const layer = Layer.effect(Service, make())"#;
