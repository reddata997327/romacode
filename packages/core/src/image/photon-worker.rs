//! Rust counterpart of the TypeScript module `romacode/packages/core/src/image/photon-worker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { parentPort } from "node:worker_threads"
//   import type { Limits } from "../image.js"
//   import { PhotonNormalize } from "./photon-normalize.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Request {
    pub content: String /* PhotonNormalize.Content */,
}
// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// `{ _tag: "Ready" } | { _tag: "Done", result: PhotonNormalize.Result }` as
/// data over postMessage: `Done` results are produced through the wasm
/// artifact the patched glue resolved - the `__ROMACODE_PHOTON_WASM_PATH`
/// override published by `PhotonNormalize.load()`, else the bundled copy -
/// so the worker starts (and answers) with the runtime's artifact.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Ready,
    Done {
        result: String /* PhotonNormalize.Result */,
    },
}

// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// Reply constructors for the worker loop; the failure path is unchanged (a
/// load throw exits before `Ready`, so the server falls back to resizing
/// in-process).
pub fn readyReply() -> Reply {
    Reply::Ready
}
pub fn doneReply(result: String /* PhotonNormalize.Result */) -> Reply {
    Reply::Done { result }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly result: PhotonNormalize.Result }

const port = parentPort
if (port) {
  // A photon load failure throws out of the worker before Ready, so the server
  // falls back to resizing in-process. A throw while resizing (a wasm panic
  // leaves the instance unusable) is left uncaught so it kills the worker
  // instead of serving later requests from a poisoned heap.
  void PhotonNormalize.load().then((photon) => {
    port.on("message", (request: Request) => {
      port.postMessage({
        _tag: "Done",
        result: PhotonNormalize.normalize(photon, request.content, request.limits),
      } satisfies Reply)
    })
    port.postMessage({ _tag: "Ready" } satisfies Reply)
  })
}"#;
