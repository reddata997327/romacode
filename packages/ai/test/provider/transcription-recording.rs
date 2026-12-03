//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/transcription-recording.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { HttpRecorder } from "@romacode/http-recorder"
//   import { Effect } from "effect"
//   import { Media } from "../../src/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const audio_SOURCE: &str = r#"fixture("hello.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const dialog_SOURCE: &str = r#"fixture("dialog.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TRANSCRIPT_SOURCE: &str = r#"/^hello,? from open ?code[.!]?$/i"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const audioRecording_SOURCE: &str = r#"{
  redact: { body: redactAudio },
  match: (incoming, recorded) =>
    incoming.method === recorded.method &&
    incoming.url === recorded.url &&
    contentType(incoming) === contentType(recorded) &&
    incoming.body === recorded.body,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const fixture = (name: string) =>
  Effect.promise(() => Bun.file(new URL(`../fixtures/audio/${name}`, import.meta.url)).bytes()).pipe(
    Effect.map((bytes) => Media.bytes(bytes, "audio/mpeg")),
  )

/** "Hello from Romacode." spoken by Deepgram Aura (`aura-2-thalia-en`, 32 kbps MP3). */
/** "Did the release ship?" (`aura-2-thalia-en`), then "Yes, it shipped this morning." (`aura-2-orion-en`). */
/** Providers disagree on "Romacode" versus "Roma Code" and on the final punctuation. */
/**
 * Request bodies are snapshotted as text, so the audio would be stored as mangled UTF-8. Replace it with a marker and
 * pin the random multipart boundary, which keeps the remaining form fields and query checked on replay.
 */
const redactAudio = (body: string) => {
  const boundary = /^--(\S+)\r\n/.exec(body)?.[1]
  if (boundary === undefined) return body.includes("\uFFFD") ? "[audio]" : body
  return body
    .replaceAll(boundary, "BOUNDARY")
    .replace(/(filename="[^"]*"\r\nContent-Type: [^\r]*\r\n\r\n)[\s\S]*?(\r\n--BOUNDARY)/, "$1[audio]$2")
}

const contentType = (snapshot: HttpRecorder.RequestSnapshot) =>
  snapshot.headers["content-type"]?.replace(/boundary=.*/, "")"#;
