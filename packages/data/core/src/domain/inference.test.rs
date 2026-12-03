//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/inference.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import {
//   import {
//   import { catalogIdentity } from "./catalog-identity"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("inference stat normalization", () => {
  test("normalizes model suffixes used by router/provider variants", () => {
    expect(normalizeInferenceModel("GPT-5-Free")).toBe("gpt-5")
    expect(normalizeInferenceModel("deepseek-v4-flash-free")).toBe("deepseek-v4-flash")
    expect(normalizeInferenceModel("deepseek-v4-flash:global")).toBe("deepseek-v4-flash")
    expect(normalizeInferenceModel("mimo-v2.5-free")).toBe("mimo-v2.5")
    expect(normalizeInferenceModel("nemotron-3-super-free")).toBe("nemotron-3-super")
    expect(normalizeInferenceModel("mimo-v2.5-free:global")).toBe("mimo-v2.5")
    expect(normalizeInferenceModel("hy3-preview:free")).toBe("hy3-preview")
  })

  test("maps normalized model ids to public authors", () => {
    expect(modelAuthor("big-pickle")).toBe("unknown")
    expect(modelAuthor("claude-sonnet-4-5")).toBe("anthropic")
    expect(modelAuthor("deepseek-v4-pro")).toBe("deepseek")
    expect(modelAuthor("gemini-3.5-flash")).toBe("google")
    expect(modelAuthor("glm-5.1")).toBe("zhipu")
    expect(modelAuthor("gpt-5.5-pro")).toBe("openai")
    expect(modelAuthor("grok-build-0.1")).toBe("xai")
    expect(modelAuthor("hy3-preview")).toBe("tencent")
    expect(modelAuthor("kimi-k2.6")).toBe("moonshot")
    expect(modelAuthor("longcat-2.5-preview")).toBe("meituan")
    expect(modelAuthor("mimo-v2-omni")).toBe("xiaomi")
    expect(modelAuthor("minimax-m2.7")).toBe("minimax")
    expect(modelAuthor("muse-spark-1.2-contributor")).toBe("meta")
    expect(modelAuthor("muse-ember-1.0")).toBe("meta")
    expect(modelAuthor("nemotron-3-super-free")).toBe("nvidia")
    expect(modelAuthor("qwen3.7-max")).toBe("qwen")
    expect(modelAuthor("alpha-gpt-next")).toBeUndefined()
    expect(modelAuthor("omen-alpha")).toBe("unknown")
    expect(modelAuthor("OMEN-ALPHA-free:global")).toBe("unknown")
  })

  test("uses provider.model to resolve romacode route providers", () => {
    expect(statModel("big-pickle", "claude-sonnet-4-5")).toBe("claude-sonnet-4-5")
    expect(statModel("big-pickle", "gpt-5-free")).toBe("gpt-5")
    expect(statModel("big-pickle", "xiaomi/mimo-v2.5")).toBe("mimo-v2.5")
    expect(statModel("big-pickle", "")).toBe("unknown")
    expect(statProvider("big-pickle", "claude-sonnet-4-5", "romacode")).toBe("anthropic")
    expect(statProvider("big-pickle", "gpt-5", "romacode")).toBe("openai")
    expect(statProvider("big-pickle", "", "romacode")).toBe("unknown")
    expect(statProvider("unknown", "", "custom-provider")).toBe("custom-provider")
  })

  test("attributes hy4 preview traffic to Tencent instead of the unknown provider", () => {
    expect(modelAuthor("hy4-preview")).toBe("tencent")
    expect(toModelAggregate(aggregate("hy4-preview", "romacode"))).toMatchObject([
      { model: "hy4-preview", provider: "tencent" },
    ])
    expect(toProviderAggregate(aggregate("hy4-preview", "romacode"))).toMatchObject([{ provider: "tencent" }])
    expect(toGeoAggregate({ ...aggregate("hy4-preview", "romacode"), country: "US" })).toMatchObject([
      { model: "hy4-preview", provider: "tencent" },
    ])
  })

  test("ignores Object.prototype keys when resolving model aliases", () => {
    ;["__proto__", "constructor", "toString", "valueOf", "hasOwnProperty"].forEach((key) => {
      expect(statModel(key, undefined)).toBe(key.toLowerCase())
      expect(statProvider(key, undefined, key)).toBe(key)
    })
  })

  test("maps oversized model ids to unknown before aggregation", () => {
    expect(statModel("x".repeat(256), "")).toBe("x".repeat(256))
    expect(statModel("x".repeat(257), "")).toBe("unknown")
    expect(statModel("big-pickle", `provider/${"x".repeat(257)}`)).toBe("unknown")

    const [query] = buildStatsQueries(new Date("2026-09-16T00:00:00.000Z"), new Date("2026-09-16T04:00:00.000Z"), {
      namespace: "inference",
      table: "generation",
      dataset: "zen",
    })
    expect(query).toContain("WHEN length(")
    expect(query).toContain(") > 256 THEN 'unknown'")
  })

  test("keeps stealth model usage without exposing the route provider", () => {
    expect(statProvider("omen-alpha", "gpt-test-model", "test-provider")).toBe("unknown")
    expect(statProvider("OMEN-ALPHA-free:global", "gpt-test-model", "test-provider")).toBe("unknown")
    expect(statProvider("omen-alpha", "", "test-provider")).toBe("unknown")
    expect(statProvider("exo-free", "gpt-test-model", "hidden-provider")).toBe("unknown")

    const exo = { ...aggregate("exo-free", "hidden-provider"), provider_model: "hidden-route-model" }
    expect(toModelAggregate(exo)).toMatchObject([{ model: "exo", provider: "unknown", requests: 1 }])
    expect(toProviderAggregate(exo)).toMatchObject([{ provider: "unknown", requests: 1 }])

    const row = { ...aggregate("omen-alpha", "test-provider"), provider_model: "gpt-test-model" }
    expect(toModelAggregate(row)).toMatchObject([{ model: "omen-alpha", provider: "unknown", requests: 1 }])
    expect(toProviderAggregate(row)).toMatchObject([{ provider: "unknown", requests: 1 }])
    expect(toGeoAggregate({ ...row, country: "US" })).toMatchObject([
      { model: "omen-alpha", provider: "unknown", country: "US", requests: 1 },
    ])
    expect(toRetentionAggregate({ ...row, cohort_date: "2026-08-10", eligible_users: "12" })).toMatchObject([
      { model: "omen-alpha", provider: "unknown", eligibleUsers: 12 },
    ])
    ;["romacode-go/union-alpha", "romacode/union-alpha"].forEach((model) => {
      expect(statModel(model, "")).toBe("union-alpha")
      expect(statProvider(model, "gpt-test-model", "test-provider")).toBe("unknown")

      const row = { ...aggregate(model, "test-provider"), provider_model: "gpt-test-model" }
      expect(toModelAggregate(row)).toMatchObject([{ model: "union-alpha", provider: "unknown", requests: 1 }])
      expect(toProviderAggregate(row)).toMatchObject([{ provider: "unknown", requests: 1 }])
      expect(toGeoAggregate({ ...row, country: "US" })).toMatchObject([
        { model: "union-alpha", provider: "unkn"#;
