//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/catalog-identity.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { catalogIdentity } from "./catalog-identity"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("stats catalog identity", () => {
  test("resolves Romacode offerings to canonical labs", () => {
    const identity = catalogIdentity({
      models: { "meituan/longcat-2.5-preview": {} },
      providers: {
        romacode: { models: { "longcat-2.5-preview-free": { canonical_model_id: "meituan/longcat-2.5-preview" } } },
        "romacode-go": {
          models: { "longcat-2.5-preview-free": { canonical_model_id: "meituan/longcat-2.5-preview" } },
        },
      },
    })

    expect(identity.offerings.get("romacode/longcat-2.5-preview-free")).toBe("meituan")
    expect(identity.offerings.get("romacode-go/longcat-2.5-preview-free")).toBe("meituan")
    expect(identity.models.get("longcat-2.5-preview")).toBe("meituan")
  })

  test("does not guess a lab for a name shared by different canonical models", () => {
    const identity = catalogIdentity({
      models: { "lab-a/model": {}, "lab-b/model": {} },
      providers: {
        romacode: { models: { "model-free": { canonical_model_id: "lab-a/model" } } },
        "romacode-go": { models: { model: { canonical_model_id: "lab-b/model" } } },
      },
    })

    expect(identity.offerings.get("romacode/model-free")).toBe("lab-a")
    expect(identity.offerings.get("romacode-go/model")).toBe("lab-b")
    expect(identity.models.has("model")).toBe(false)
  })

  test("accepts provider IDs that are already canonical catalog IDs", () => {
    const identity = catalogIdentity({
      models: { "romacode/direct-model": {} },
      providers: { romacode: { models: { "direct-model": {} } } },
    })

    expect(identity.offerings.get("romacode/direct-model")).toBe("romacode")
    expect(identity.models.get("direct-model")).toBe("romacode")
  })

  test("rejects a catalog without published canonical identities", () => {
    expect(() => catalogIdentity({ models: {}, providers: { romacode: { models: { model: {} } } } })).toThrow(
      "Model catalog has no canonical Romacode offerings",
    )
  })
})"#;
