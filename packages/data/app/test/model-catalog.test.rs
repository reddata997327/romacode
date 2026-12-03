//! Rust counterpart of the TypeScript module `romacode/packages/data/app/test/model-catalog.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { buildModelCatalog } from "../src/routes/model-catalog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const listing = (overrides: Record<string, unknown> = {}) => ({
  id: "exo-free",
  name: "Exo Free",
  release_date: "2026-09-23",
  modalities: { input: ["text", "image", "video"], output: ["text"] },
  limit: { context: 1048576, input: 524288, output: 524288 },
  cost: { input: 0, output: 0 },
  ...overrides,
})

describe("free models", () => {
  test("lists current $0 Romacode offerings and drops ended or paid ones", () => {
    const catalog = buildModelCatalog([], {
      romacode: {
        models: {
          "hy4-flash-free": listing({ id: "hy4-flash-free" }),
          "ended-free": listing({ id: "ended-free", status: "deprecated" }),
          paid: listing({ id: "paid", cost: { input: 1, output: 2 } }),
        },
      },
      openrouter: { models: { "other-free": listing({ id: "other-free" }) } },
    })

    expect(catalog.freeModels).toEqual(["hy4-flash"])
  })
})

describe("stealth model specs", () => {
  test("reads public specs for stealth models from Romacode provider listings", () => {
    const catalog = buildModelCatalog([], {
      romacode: {
        id: "romacode",
        models: { "exo-free": listing(), "gpt-5-nano": listing({ id: "gpt-5-nano" }) },
      },
      "nano-gpt": { id: "nano-gpt", models: { "stealth/exo-alpha": listing({ limit: { context: 1 } }) } },
    })

    expect(catalog.stealthSpecs).toEqual({
      "exo": {
        knowledge: undefined,
        releaseDate: "2026-09-23",
        limit: { context: 1048576, output: 524288 },
        modalities: { input: ["text", "image", "video"], output: ["text"] },
      },
    })
  })

  test("prefers the romacode listing over romacode-go", () => {
    const catalog = buildModelCatalog([], {
      romacode: { models: { "exo-free": listing() } },
      "romacode-go": { models: { "exo-free": listing({ release_date: "2026-01-01" }) } },
    })

    expect(catalog.stealthSpecs["exo"]?.releaseDate).toBe("2026-09-23")
  })

  test("leaves stealth models out of the lab catalog", () => {
    const catalog = buildModelCatalog([], { romacode: { models: { "exo-free": listing() } } })

    expect(catalog.models).toEqual([])
    expect(catalog.labs).toEqual([])
  })
})"#;
