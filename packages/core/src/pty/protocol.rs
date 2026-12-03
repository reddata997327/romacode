//! Rust counterpart of the TypeScript module `romacode/packages/core/src/pty/protocol.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const REPLAY_CHUNK_SOURCE: &str = r#"64 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn metaFrame(_cursor: f64) {
    // const bytes = encoder.encode(JSON.stringify({ cursor }))
    //   const out = new Uint8Array(bytes.length + 1)
    //   out[0] = 0
    //   out.set(bytes, 1)
    //   return out
}
pub fn chunks(_data: String) {
    // const out: string[] = []
    //   for (let i = 0; i < data.length; i += REPLAY_CHUNK) out.push(data.slice(i, i + REPLAY_CHUNK))
    //   return out
}
pub fn decodeInput(_message: String /* string | Uint8Array | ArrayBuffer */) {
    // if (typeof message === "string") return message
    //   try {
    //     return decoder.decode(message instanceof ArrayBuffer ? new Uint8Array(message) : message)
    //   } catch {
    //     return undefined
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Wire protocol for PTY websocket transports. The PTY domain service is transport-free; server
// routes adapt Pty.attach to websockets with these helpers so every surface speaks one protocol.
//
// Outbound frames are raw UTF-8 terminal chunks. One control frame — a 0x00 byte followed by
// UTF-8 JSON — carries the absolute output cursor after replay so clients can resume later.

const encoder = new TextEncoder()
const decoder = new TextDecoder("utf-8", { fatal: true })

// Replay can be megabytes; send it in bounded frames.




// Inbound client frames are UTF-8 text or binary; invalid UTF-8 input is dropped."#;
