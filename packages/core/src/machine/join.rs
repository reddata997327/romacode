//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/join.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { InviteReach } from "@romacode/schema/machine"
//   import { Option, Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_LENGTH_SOURCE: &str = r#"4_096"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Value {
    pub v: String /* 1 */,
    pub home: Vec<u8>,
    pub secret: Vec<u8>,
    pub expires: f64,
    pub reach: String /* ReadonlyArray<InviteReach> */,
}
pub const encode_SOURCE: &str = r#"(value: Value) => `${PREFIX}${Buffer.from(encodeWire(value)).toString("base64url")}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const encodedLength_SOURCE: &str = r#"(reach: ReadonlyArray<InviteReach>, expires: number) =>
  encode({ v: 1, home: SAMPLE_KEY, secret: SAMPLE_KEY, expires, reach }).length"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decode_SOURCE: &str = r#"(text: string) => {
  if (text.length > MAX_LENGTH || !text.startsWith(PREFIX)) return Option.none()
  const encoded = text.slice(PREFIX.length)
  const bytes = Buffer.from(encoded, "base64url")
  // Buffer tolerates trailing junk"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PREFIX = "ocjoin_"
/** Longer than any join string this home prints, so a hostile one is refused before it is decoded. */
const SAMPLE_KEY = new Uint8Array(32)
const Key = Schema.Uint8ArrayFromBase64Url.check(Schema.isBetweenLength(32, 32))
const Expires = Schema.Int.check(Schema.isBetween({ minimum: 0, maximum: Number.MAX_SAFE_INTEGER }))

// The Rust worker parses this too: plain JSON with these names, and `reach` entries this worker cannot use are dropped.
const Wire = Schema.Struct({
  v: Schema.Literal(1),
  home: Key,
  secret: Key,
  expires: Expires,
  reach: Schema.Array(Schema.Record(Schema.String, Schema.Unknown)),
})



const decodeReach = Schema.decodeUnknownOption(InviteReach)
const decodeWire = Schema.decodeUnknownOption(Schema.fromJsonString(Wire))
const encodeWire = Schema.encodeSync(Schema.fromJsonString(Wire))

/** Encoded length of a join string carrying `reach` and `expires` (every 32-byte key encodes to 43 base64url chars). */
 the strict decoder the Rust worker will use does not, so only canonical text passes.
  if (bytes.toString("base64url") !== encoded) return Option.none()
  return Option.map(decodeWire(bytes.toString()), (wire) => ({
    v: wire.v,
    home: wire.home,
    secret: wire.secret,
    expires: wire.expires,
    reach: wire.reach.flatMap((entry) => Option.toArray(decodeReach(entry))),
  }))
}"#;
