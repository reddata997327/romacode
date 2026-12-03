//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/tunnel-machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_TUNNELS: i64 = 64;
pub type Entry = String /* /** The slot is claimed before the first `await`, so concurrent opens cannot pass the cap. 
  | { readonly status: "connecting" }
  | {
      readonly status: "open"
      readonly reading: boolean
      readonly writing: boolean
      /** The desktop has read EOF. 
      readonly readEnded: boolean
      /** The desktop's final write flushed. 
      readonly writeEnded: boolean
      /** The socket's first error */; // original: type Entry = /** The slot is claimed before the first `await`, so concurrent opens cannot pass the cap. 
  | { readonly status: "connecting" }
  | {
      readonly status: "open"
      readonly reading: boolean
      readonly writing: boolean
      /** The desktop has read EOF. 
      readonly readEnded: boolean
      /** The desktop's final write flushed. 
      readonly writeEnded: boolean
      /** The socket's first error
pub type State = String /* | { readonly status: "active" */; // original: type State = | { readonly status: "active"
#[derive(Debug, Clone, PartialEq)]
pub enum ReadOutcome {
    Chunk,
    Eof,
    Error,
    Interrupted,
}
impl ReadOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReadOutcome::Chunk => "chunk",
            ReadOutcome::Eof => "eof",
            ReadOutcome::Error => "error",
            ReadOutcome::Interrupted => "interrupted",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum WriteOutcome {
    Ok,
    Error,
    Interrupted,
}
impl WriteOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            WriteOutcome::Ok => "ok",
            WriteOutcome::Error => "error",
            WriteOutcome::Interrupted => "interrupted",
        }
    }
}
pub type Event = String /* | { readonly type: "open.started" */; // original: type Event = | { readonly type: "open.started"
pub type SocketEffect = String /* { readonly type: "destroy-socket" */; // original: type SocketEffect = { readonly type: "destroy-socket"
pub type Transition = String /* { readonly state: State */; // original: type Transition = { readonly state: State
pub const initial_SOURCE: &str = r#"(): State => ({ status: "active", entries: new Map() })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Transition).
pub fn transition(_state: State, _event: Event) {
    // if (state.status === "disposed") {
    //     // A connect that lands after disposal still owns a socket.
    //     if (event.type === "open.connected" || event.type === "open.failed") return destroy(state, event.id)
    //
    //     return unchanged(state)
    //   }
    //
    //   if (event.type === "disposed")
    //     return { state: DISPOSED, effects: Array.from(state.entries.keys(), (id) => ({ type: "destroy-socket", id })) }
    //   const entry = state.entries.get(event.id)
    //
    //   switch (event.type) {
    //     case "open.started":
    //       if (entry || state.entries.size >= MAX_TUNNELS) return unchanged(state)
    //
    //       return { state: put(state, event.id, { status: "connecting" }), effects: [] }
    //     case "open.connected":
    //       // Closed while connecting: the socket has no slot to return to.
    //       if (!entry) return destroy(state, event.id)
    //
    //       if (entry.status !== "connecting") return unchanged(state)
    //
    //       return {
    //         state: put(state, event.id, {
    //           status: "open",
    //           reading: false,
    //           writing: false,
    //           readEnded: false,
    //           writeEnded: false,
    //           error: undefined,
    //         }),
    //         effects: [],
    //       }
    //     case "open.failed":
    //     case "tunnel.closed":
    //       return entry ? evict(state, event.id) : unchanged(state)
    //   }
    //
    //   if (entry?.status !== "open") return unchanged(state)
    //
    //   switch (event.type) {
    //     case "socket.errored":
    //       if (entry.error) return unchanged(state)
    //
    //       return { state: put(state, event.id, { ...entry, error: event.error }), effects: [] }
    //     case "socket.closed":
    //       if (entry.reading || entry.writing || !entry.readEnded) return unchanged(state)
    //
    //       return evict(state, event.id)
    //     case "read.started":
    //       if (entry.reading) return unchanged(state)
    //
    //       return { state: put(state, event.id, { ...entry, reading: true }), effects: [] }
    //     case "read.settled": {
    //       if (!entry.reading) return unchanged(state)
    //       const readEnded = entry.readEnded || event.outcome === "eof"
    //
    //       if (event.outcome === "error" || (readEnded && (entry.writeEnded || event.socketClosed)))
    //         return evict(state, event.id)
    //
    // // ... (truncated 16 lines)
}
pub fn openError(_state: State) {
    // if (state.status === "disposed") return new Error("Browser attachment is closed.")
    //
    //   if (state.entries.size >= MAX_TUNNELS)
    //     return new Error(`Browser attachment has reached its ${MAX_TUNNELS}-connection limit.`)
}
pub fn isOpen(_state: State, _id: String) {
    // return state.status === "active" && state.entries.get(id)?.status === "open"
}
pub fn readError(_state: State, _id: String) {
    // const entry = state.status === "active" ? state.entries.get(id) : undefined
    //
    //   if (entry?.status !== "open") return new Error("Browser tunnel is closed or unknown.")
    //
    //   if (entry.reading) return new Error("Only one read may be pending per browser tunnel.")
}
pub fn writeError(_state: State, _id: String) {
    // const entry = state.status === "active" ? state.entries.get(id) : undefined
    //
    //   if (entry?.status !== "open" || entry.writeEnded) return new Error("Browser tunnel is not writable.")
    //
    //   if (entry.error) return entry.error
    //
    //   if (entry.writing) return new Error("Only one write may be pending per browser tunnel.")
}
pub fn socketError(_state: State, _id: String) {
    // const entry = state.status === "active" ? state.entries.get(id) : undefined
    //
    //   return entry?.status === "open" ? entry.error : undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The server end of one desktop attachment's TCP tunnels. A tunnel leaves the pool when the desktop
// closes it or once both directions are finished, so a lost `tunnel.close` cannot hold a slot forever.

 the next read reports it. */
      readonly error: Error | undefined
    }

 readonly entries: ReadonlyMap<string, Entry> }
  | { readonly status: "disposed" }

 readonly id: string }
  | { readonly type: "open.connected"; readonly id: string }
  | { readonly type: "open.failed"; readonly id: string }
  | { readonly type: "socket.errored"; readonly id: string; readonly error: Error }
  | { readonly type: "socket.closed"; readonly id: string }
  | { readonly type: "read.started"; readonly id: string }
  | { readonly type: "read.settled"; readonly id: string; readonly outcome: ReadOutcome; readonly socketClosed: boolean }
  | { readonly type: "write.started"; readonly id: string }
  | {
      readonly type: "write.settled"
      readonly id: string
      readonly end: boolean
      readonly outcome: WriteOutcome
      readonly socketClosed: boolean
    }
  | { readonly type: "tunnel.closed"; readonly id: string }
  | { readonly type: "disposed" }

 readonly id: string }

 readonly effects: readonly SocketEffect[] }

const DISPOSED: State = { status: "disposed" }



/** Why `open` cannot claim a slot, if it cannot. */


/** Whether `id` is connected and still in the pool. */


/** Why `read` cannot start on `id`, if it cannot. */


/** Why `write` cannot start on `id`, if it cannot. */


/** The socket error recorded for `id`. */


function put(state: Extract<State, { status: "active" }>, id: string, entry: Entry): State {
  return { status: "active", entries: new Map(state.entries).set(id, entry) }
}

function evict(state: Extract<State, { status: "active" }>, id: string): Transition {
  const entries = new Map(state.entries)
  entries.delete(id)

  return { state: { status: "active", entries }, effects: [{ type: "destroy-socket", id }] }
}

function destroy(state: State, id: string): Transition {
  return { state, effects: [{ type: "destroy-socket", id }] }
}

function unchanged(state: State): Transition {
  return { state, effects: [] }
}"#;
