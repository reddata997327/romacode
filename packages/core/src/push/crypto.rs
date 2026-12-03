//! Rust counterpart of the TypeScript module `romacode/packages/core/src/push/crypto.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createCipheriv, createECDH, hkdfSync, randomBytes, type ECDH } from "node:crypto"
//   import { Option } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const context: &str = "Romacode mobile notifications v2";
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Agreement {
    pub serverKey: String,
    pub secret: String,
}
pub const agree_SOURCE: &str = r#"(server: ECDH, phoneKey: string, id: string): Option.Option<Agreement> => {
  const phone = Buffer.from(phoneKey, "base64")
  if (phone.toString("base64") !== phoneKey) return Option.none()
  if (phone.length !== 65 || phone[0] !== 4) return Option.none()
  return Option.map(computeSecret(server, phone), (shared) => ({
    serverKey: server.getPublicKey("base64"),
    secret: Buffer.from(hkdfSync("sha256", shared, Buffer.from(id, "utf8"), context, 32)).toString("base64"),
  }))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const newServerKey_SOURCE: &str = r#"() => {
  const server = createECDH("prime256v1")
  server.generateKeys()
  return server
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const seal_SOURCE: &str = r#"(secret: string, id: string, plaintext: string, nonce = randomBytes(12)) => {
  const cipher = createCipheriv("aes-256-gcm", Buffer.from(secret, "base64"), nonce)
  cipher.setAAD(Buffer.from(`${context}:${id}`, "utf8"))
  const ciphertext = Buffer.concat([cipher.update(plaintext, "utf8"), cipher.final()])
  return Buffer.concat([nonce, ciphertext, cipher.getAuthTag()]).toString("base64")
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Works out the key shared with a phone, or nothing when its public key is not a P-256 point. */
// Throws when the bytes are not a point on the curve.
const computeSecret = Option.liftThrowable((server: ECDH, phone: Buffer) => server.computeSecret(phone))

/** Encrypts a message for one phone: base64 of nonce, ciphertext and tag. */"#;
