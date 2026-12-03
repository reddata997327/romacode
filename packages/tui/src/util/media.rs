//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/media.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mediaHashFromUri, type RomacodeClient } from "@romacode/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type MediaCache = String /* ReturnType<typeof createMediaCache> */; // original: type MediaCache = ReturnType<typeof createMediaCache>
pub fn createMediaCache(_api: String /* () => { experimental: { media: Pick<RomacodeClient["experimental"]["media"], "get"> } } */) {
    // const bytes = new Map<string, Uint8Array>()
    //   const inflight = new Map<string, Promise<Uint8Array>>()
    //
    //   return {
    //     peek: (uri: string) => {
    //       const hash = mediaHashFromUri(uri)
    //       return hash ? bytes.get(hash) : undefined
    //     },
    //     read: (uri: string) => {
    //       const hash = mediaHashFromUri(uri)
    //       if (!hash) return Promise.reject(new Error(`Not a media ref: ${uri}`))
    //       const cached = bytes.get(hash)
    //       if (cached) return Promise.resolve(cached)
    //       const pending =
    //         inflight.get(hash) ??
    //         api()
    //           .experimental.media.get({ hash })
    //           .then((result) => {
    //             bytes.set(hash, result)
    //             return result
    //           })
    //           .finally(() => inflight.delete(hash))
    //       inflight.set(hash, pending)
    //       return pending
    //     },
    //   }
}
pub fn isMissingMedia(_error: String) {
    // return error instanceof Error && error.name === "FileNotFoundError"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Bytes for `media:<hash>` refs, read from the server the first time something shows or restores them. A hash names
 * its bytes, so entries stay valid across reconnects.
 */


/** The server answered that the blob is gone (404), as opposed to a failure where it may still exist. */"#;
