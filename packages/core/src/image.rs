//! Rust counterpart of the TypeScript module `romacode/packages/core/src/image.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { base64ToBytes, bytesToBase64 } from "@romacode/util/base64"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import type { FileSystem } from "./filesystem.js"
//   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct ResizerUnavailableError {
}

impl ResizerUnavailableError {
}
#[derive(Debug, Clone, Default)]
pub struct DecodeError {
}

impl DecodeError {
}
#[derive(Debug, Clone, Default)]
pub struct SizeError {
}

impl SizeError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Limits {
    pub autoResize: bool,
    pub maxWidth: f64,
    pub maxHeight: f64,
    pub maxBase64Bytes: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResizerInput {
    pub bytes: Vec<u8>,
    pub mime: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResizerOutput {
    pub bytes: Vec<u8>,
    pub mime: String,
}
pub type Resizer = String /* (input: ResizerInput) => ResizerOutput | undefined | Promise<ResizerOutput | undefined> */; // original: type Resizer = (input: ResizerInput) => ResizerOutput | undefined | Promise<ResizerOutput | undefined>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Editor {
    pub configure: String /* (limits: Partial<Limits>) => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub normalize: String /* ( */,
    pub resource: String /* string, */,
    pub content: String /* FileSystem.Content & { readonly encoding: "base64" }, */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const configured_SOURCE: &str = r#"(resizer?: Resizer) => makeLocationNode({ service: Service, layer: layer(resizer), deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#",
) {}

) {
  override get message() {
    return `Image could not be decoded: ${this.resource}`
  }
}

) {
  override get message() {
    if (this.width <= 0 || this.height <= 0)
      return `Image ${this.resource} has base64 size ${this.bytes}, exceeding configured limit ${this.maxBytes} bytes`
    return `Image ${this.resource} is ${this.width}x${this.height} with base64 size ${this.bytes}, exceeding configured limits ${this.maxWidth}x${this.maxHeight}/${this.maxBytes} bytes`
  }
}

/**
 * Host-supplied image resizer for runtimes without the built-in Photon WASM
 * module (such as workerd). Called when `media.image.auto_resize` is enabled;
 * when disabled, `Image` enforces `maxBase64Bytes` directly and skips calling
 * the resizer. Return `undefined` to keep the original image untouched (subject
 * to `limits.maxBase64Bytes`), or return resized bytes with an output MIME type
 * of `image/png`, `image/jpeg`, `image/gif`, or `image/webp` within
 * `limits.maxWidth` / `limits.maxHeight`. Throwing, rejecting, or returning an
 * empty or unsupported output logs a warning and fails with
 * `ResizerUnavailableError` so callers fall back gracefully instead of
 * rejecting the prompt on transient service failures.
 */




const makeState = () =>
  State.create<Limits, Editor>({
    name: "image",
    initial: () => ({
      autoResize: true,
      maxWidth: 2_000,
      maxHeight: 2_000,
      maxBase64Bytes: 5 * 1024 * 1024,
    }),
    editor: (editor) => ({
      configure: (limits) => {
        if (limits.autoResize !== undefined) editor.autoResize = limits.autoResize
        if (limits.maxWidth !== undefined) editor.maxWidth = limits.maxWidth
        if (limits.maxHeight !== undefined) editor.maxHeight = limits.maxHeight
        if (limits.maxBase64Bytes !== undefined) editor.maxBase64Bytes = limits.maxBase64Bytes
      },
    }),
  })

const sizeError = (resource: string, bytes: number, limits: Readonly<Limits>) =>
  new SizeError({
    resource,
    width: 0,
    height: 0,
    bytes,
    maxWidth: limits.maxWidth,
    maxHeight: limits.maxHeight,
    maxBytes: limits.maxBase64Bytes,
  })

const ALLOWED_OUTPUT_MIMES = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"])

const fallbackError = (resource: string, encodedBytes: number, limits: Readonly<Limits>) =>
  encodedBytes > limits.maxBase64Bytes ? sizeError(resource, encodedBytes, limits) : new ResizerUnavailableError()

const layer = (resizer?: Resizer) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const state = makeState()
      if (resizer !== undefined) {
        const normalize = Effect.fn("Image.normalize")(function* (
          resource: string,
          content: FileSystem.Content & { readonly encoding: "base64" },
        ) {
          const limits = state.get()
          if (!limits.autoResize) {
            if (content.content.length > limits.maxBase64Bytes)
              return yield* sizeError(resource, content.content.length, limits)
            return content
          }
          const bytes = yield* Effect.try({
            try: () => base64ToBytes(content.content),
            catch: () => new DecodeError({ resource }),
          })
          if (bytes.length === 0) return yield* new DecodeError({ resource })
          const result = yield* Effect.tryPromise({
            try: async () => resizer({ bytes, mime: content.mime, limits: { ...limits } }),
            catch: (cause) => cause,
          }).pipe(
            Effect.catch((cause) =>
              Effect.logWarning("image.resizer_failed").pipe(
                Effect.annotateLogs({ resource, error: String(cause) }),
                Effect.andThen(Effect.fail(fallbackError(resource, content.content.length, limits))),
              ),
            ),
          )
          if (result === undefined) {
            if (content.content.length > limits.maxBase64Bytes)
              return yield* sizeError(resource, content.content.length, limits)
            return content
          }
          const mime = result.mime.toLowerCase()
          if (result.bytes.length === 0 || !ALLOWED_OUTPUT_MIMES.has(mime)) {
            yield* Effect.logWarning("image.resizer_invalid_output").pipe(
              Effect.annotateLogs({ resource, mime: result.mime, bytes: result.bytes.length }),
            )
            return yield* fallbackError(resource, content.content.length, limits)
          }
          const encodedBytes = Math.ceil(result.bytes.length / 3) * 4
          if (encodedBytes > limits.maxBase64Bytes) return yield* sizeError(resource, encodedBytes, limits)
          return { ...content, content: bytesToBase64(result.bytes), encoding: "base64" as const, mime }
        })
        return Service.of({ transform: state.transform, reload: state.reload, normalize })
      }
      const loadAdapter = yield* Effect.cached(
        Effect.tryPromise({
          try: () => import("./image/photon.js"),
          catch: () => new ResizerUnavailableError(),
        }).pipe(Effect.flatMap((adapter) => adapter.make)),
      )
      const normalize = Effect.fn("Image.normalize")(function* (
        resource: string,
        content: FileSystem.Content & { readonly encoding: "base64" },
      ) {
        const normalize = yield* loadAdapter
        return yield* normalize(resource, content, state.get())
      })
      return Service.of({ transform: state.transform, reload: state.reload, normalize })
    }),
  )"#;
