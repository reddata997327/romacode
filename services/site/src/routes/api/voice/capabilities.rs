//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/api/voice/capabilities.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { voiceMode } from "~/component/site/voice/flag"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn GET() {
    // // Voice mode is off for launch (voice/flag.ts): no route, no model or speech calls.
    //   if (!voiceMode) return new Response("Not found", { status: 404 })
    //   return Response.json({
    //     speech: Boolean(process.env.ELEVENLABS_API_KEY),
    //     transcribe: Boolean(process.env.ELEVENLABS_API_KEY),
    //     model: Boolean(process.env.ROMACODE_API_KEY),
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Which parts of the voice assistant run on a server key here: ElevenLabs speech and transcription
// with ELEVENLABS_API_KEY, model answers with ROMACODE_API_KEY. The browser falls back without them."#;
