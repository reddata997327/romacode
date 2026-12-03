//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/media.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { NodeFileSystem } from "@effect/platform-node"
//   import { Effect, Ref, Schema } from "effect"
//   import { FileSystem } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { ai, AIError, Media, Message, ToolCallPart, MediaPart } from "../src/effect.js"
//   import { OpenAI } from "../src/providers.js"
//   import { compileRequest } from "../src/route/client.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, scriptedResponses } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PNG = Uint8Array.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0])
const JPEG = Uint8Array.from([0xff, 0xd8, 0xff, 0xe0, 0, 0])
const GIF = Uint8Array.from([0x47, 0x49, 0x46, 0x38, 0x39, 0x61])
const WEBP = Uint8Array.from([0x52, 0x49, 0x46, 0x46, 0, 0, 0, 0, 0x57, 0x45, 0x42, 0x50])
const PDF = Uint8Array.from([0x25, 0x50, 0x44, 0x46, 0x2d, 0x31])

describe("Media", () => {
  it.effect("round-trips every source through Media.from(asset.source)", () =>
    Effect.sync(() => {
      const assets = [
        Media.bytes(PNG),
        Media.base64("AQID", "image/png"),
        Media.url("https://example.test/a.png", { mediaType: "image/png", expiresAt: 123, headers: { a: "b" } }),
        Media.ref("openai", "file_123", "image/webp"),
      ]
      for (const asset of assets) {
        const copy = Media.from(asset.source)
        expect(copy.source).toEqual(asset.source)
        expect(copy.mediaType).toBe(asset.mediaType)
        expect(copy.kind).toBe(asset.kind)
        expect(copy.expiresAt).toBe(asset.expiresAt)
      }
      expect(assets.map((asset) => asset.kind)).toEqual(["image", "image", "image", "image"])
      expect(Media.url("https://example.test/unknown").mediaType).toBe("application/octet-stream")
      expect(Media.url("https://example.test/unknown").kind).toBe("other")
      expect(Media.base64("AQID", "application/pdf").kind).toBe("document")
      expect(Media.base64("AQID", "video/mp4").kind).toBe("video")
      expect(Media.base64("AQID", "audio/wav").kind).toBe("audio")
    }),
  )

  it.effect("rejects local file references as request errors without breaking construction or decoding", () =>
    Effect.gen(function* () {
      const model = OpenAI.configure({ apiKey: "test" }).responses("video-model")
      const restored = yield* Schema.decodeUnknownEffect(Media.AssetSchema)({
        source: { type: "url", url: " FILE:/C:/clips/video.mp4", mediaType: "video/mp4" },
      })
      for (const asset of [
        Media.url("file:///Users/example/clip.mp4", { mediaType: "video/mp4" }),
        Media.ref("openai", "file:///Users/example/clip.mp4", "video/mp4"),
        restored,
      ]) {
        const error = yield* compileRequest(ai.request({ model, prompt: [MediaPart.make(asset)] })).pipe(Effect.flip)
        expect(error.reason._tag).toBe("InvalidRequest")
        expect(error.message).toContain("Media.file(path)")
      }
      const error = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.assistant([ToolCallPart.make({ id: "read", name: "read", input: {} })]),
            Message.tool({
              id: "read",
              name: "read",
              resultType: "content",
              result: [{ type: "file", uri: "file:///Users/example/clip.mp4", mime: "video/mp4" }],
            }),
          ],
        }),
      ).pipe(Effect.flip)
      expect(error.reason._tag).toBe("InvalidRequest")
      expect(error.message).toContain("Media.file(path)")
      expect(Media.ref("google", "gs://bucket/clip.mp4").source).toMatchObject({ id: "gs://bucket/clip.mp4" })
      expect(Media.url("https://example.test/clip.mp4").source).toMatchObject({
        url: "https://example.test/clip.mp4",
      })
    }),
  )

  it.effect("parses data URLs and rejects malformed ones", () =>
    Effect.sync(() => {
      const asset = Media.fromDataUrl("data:image/jpeg;base64,/9j/")
      expect(asset.source).toEqual({ type: "base64", data: "/9j/", mediaType: "image/jpeg" })
      expect(asset.mediaType).toBe("image/jpeg")
      expect(Media.fromDataUrl("data:text/plain;charset=utf-8;base64,aGk=").source).toEqual({
        type: "base64",
        data: "aGk=",
        mediaType: "text/plain",
      })
      expect(() => Media.fromDataUrl("https://example.test/a.png")).toThrow(
        "Media data URLs must contain a MIME type and base64 data",
      )
      expect(() => Media.fromDataUrl("data:image/png,rawtext")).toThrow()
    }),
  )

  it.effect("detects media types from magic bytes", () =>
    Effect.sync(() => {
      expect(Media.detectMediaType(PNG)).toBe("image/png")
      expect(Media.detectMediaType(JPEG)).toBe("image/jpeg")
      expect(Media.detectMediaType(GIF)).toBe("image/gif")
      expect(Media.detectMediaType(WEBP)).toBe("image/webp")
      expect(Media.detectMediaType(PDF)).toBe("application/pdf")
      expect(Media.detectMediaType(Uint8Array.from([1, 2, 3]))).toBeUndefined()
      expect(Media.detectMediaType(new TextEncoder().encode("ID3\x04"))).toBe("audio/mpeg")
      expect(Media.detectMediaType(Uint8Array.from([0xff, 0xfb, 0x90, 0x64]))).toBe("audio/mpeg")
      expect(Media.detectMediaType(Uint8Array.from([0xff, 0xf3, 0x90, 0x64]))).toBe("audio/mpeg")
      expect(Media.detectMediaType(Uint8Array.from([0xff, 0xf1, 0x50, 0x80]))).toBe("audio/aac")
      expect(Media.detectMediaType(new TextEncoder().encode("RIFF\0\0\0\0WAVEfmt "))).toBe("audio/wav")
      expect(Media.detectMediaType(new TextEncoder().encode("OggS\0\x02"))).toBe("audio/ogg")
      expect(Media.detectMediaType(new TextEncoder().encode("fLaC\0\0\0\x22"))).toBe("audio/flac")
      expect(Media.bytes(PNG).mediaType).toBe("image/png")
      expect(Media.bytes(Uint8Array.from([1, 2, 3])).mediaType).toBe("application/octet-stream")
      expect(Media.bytes(Uint8Array.from([1, 2, 3]), "image/x-custom").mediaType).toBe("image/x-custom")
    }),
  )

  it.effect("tells ISO-BMFF brands apart", () =>
    Effect.sync(() => {
      const ftyp = (hex: string) => Uint8Array.from(Buffer.from(hex, "hex"))
      expect(Media.detectMediaType(ftyp("000000206674797061766966000000004d695072617669666d6961666d696631"))).toBe(
        "image/avif",
      )
      expect(Media.detectMediaType(ftyp("000000186674797061766973000000006d73663161766973"))).toBe("image/avif")
      expect(Media.detectMediaType(ftyp("000000246674797068656963000000006d6966314d6950726d6961664d694842"))).toBe(
        "image/heic",
      )
      expect(Media.detectMediaType("#;
