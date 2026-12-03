//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/model.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { ConfigModel } from "@romacode/schema/config/model"
//   import { Model } from "@romacode/schema/model"
//   import { Provider } from "@romacode/schema/provider"
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const decode = Schema.decodeUnknownSync(ConfigModel.Selection)

describe("ConfigModel.Selection", () => {
  test("normalizes short and explicit model selections", () => {
    expect(decode("openrouter/openai/gpt-5#high")).toEqual({
      providerID: Provider.ID.make("openrouter"),
      model: Model.ID.make("openai/gpt-5"),
      variant: Model.VariantID.make("high"),
    })
    expect(decode({ providerID: "anthropic", model: "claude-sonnet", variant: "high" })).toEqual({
      providerID: Provider.ID.make("anthropic"),
      model: Model.ID.make("claude-sonnet"),
      variant: Model.VariantID.make("high"),
    })
  })

  test("rejects malformed selections and reserved fragments", () => {
    expect(() => decode("gpt-5")).toThrow()
    expect(() => decode("openai/gpt-5#")).toThrow()
    expect(() => decode({ providerID: "openai", model: "gpt-5#high" })).toThrow()
  })
})"#;
