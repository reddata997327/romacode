# The plugin ABI

The contract between romacode and its TypeScript plugins: what a plugin
registers, what crosses the wire between the host (the TUI process) and the
guests (the plugin's mounts on the shared Bun process), and how the exchange
is timed.

## Where each piece lives

* `crates/plugin-abi` — the contract itself: the manifest, the request and
  reply types, and the JSON Schema (`schema/v2.json`, regenerate with
  `bun run script/gen/plugin-schema.ts`). The SDK a plugin compiles against
  is this crate; the types are `#[non_exhaustive]` unless a host builds it
  with the `host` feature.
* `crates/plugin/src/script/romacode-plugin.d.ts` — the types a script plugin
  sees for the module `romacode:plugin` (the contract's definitions, plus the
  host namespace that mirrors the server API). `bun run check:plugin-types`
  verifies it against the schema shape-by-shape.
* `crates/plugin/src/pipe/` — the pipe: the host side in Rust (`pipe/mod.rs`,
  `tree.rs`, `wire.rs`, `proto.rs`), the JS host that runs on Bun (`host.ts`,
  written to a private directory at start), and the V2 compatibility layer
  the JS host imports (`compat.js`, embedded with `include_str!`).

## The wire

A plugin registers a **manifest** (its routes, commands, claims and the
surfaces it renders). The host's `call` sends a **Request**; the plugin's
sends a **HostRequest** — each answered by the type the request's kind names
in the schema's `x-messages` table. JSON readers ignore unknown fields, so a
later 2.x that adds fields does not break an older plugin's source.

## Timing

No UI frame waits for JS. The pipe applies returned effects in call order,
pushes watched reads before the events that depend on them, and acknowledges
each mount revision before adopting another tree. Every mount may have only
one tree awaiting adoption.

The JS host's inbound queue is bounded. A **read** whose snapshot does not
fit the queue fails in place — the value never reaches the JS host, so the
host cannot keep a stale value silently: the read is settled as a failed read
with the room it charged returned, and the plugin retries. A **ping** is only
a question: a full queue answers none, its sequence number is freed again, no
skip takes the room a settlement needs, and the sender asks again. A
**settlement** (the reply to a call) always has room: it is what retires the
number the call took.

## Supervision

The pipe restarts the Bun process on failure; the plugins that did not
misbehave keep their last accepted trees while they reactivate. The oldest
Bun the JS host runs on is 1.4.0 (`pipe::OLDEST_BUN`) — a romacode binary
whose own Bun is older does not start the JS host.
