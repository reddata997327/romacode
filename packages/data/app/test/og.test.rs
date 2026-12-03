//! Rust counterpart of the TypeScript module `romacode/packages/data/app/test/og.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, mock, test } from "bun:test"
//   import { readdir, rm } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import path from "node:path"
//   import { buildOgWorker } from "../script/build-og-worker"
//   import { parsePath } from "../src/lib/data-path"
//   import type { OgCard } from "../src/og/card"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const { labOgCard, modelOgCard, ogImageAlt, ogImageUrl, ogVersion } = await import("../src/og/card-data")

// The real in-process renderer, counted, and an in-memory stand-in for the Worker's edge cache, which local runs lack.
// `#resource` resolves to this same module, so take the real functions before replacing it.
const resource = { ...(await import("../src/lib/resource.node")) }
const renders: OgCard[] = []
const failing = new Set<string>()
const cached = new Map<string, Response>()
mock.module("#resource", () => ({
  ...resource,
  renderOgCard: (card: OgCard) => {
    renders.push(card)
    if (failing.has(card.path)) return Promise.reject(new Error("The renderer is down"))
    return resource.renderOgCard(card)
  },
  edgeCache: () => ({
    match: async (key: Request) => cached.get(key.url)?.clone(),
    put: async (key: Request, response: Response) => {
      cached.set(key.url, response)
    },
  }),
}))
const { ogResponse } = await import("../src/og/response")

const updatedAt = "2026-11-08T01:18:52.000Z"
const labs = [{ id: "thinkingmachines" }, { id: "nvidia" }]
const inkling = {
  path: "/data/thinkingmachines/inkling-2-small",
  catalog: { entry: { name: "Inkling 2 Small", lab: "thinkingmachines" }, labs },
  stats: {
    model: "inkling-2-small",
    provider: "thinkingmachines",
    rank: 20,
    totals: { tokens: 357_956_989_789 },
    usage: [
      { start: "2026-11-04", tokens: 0 },
      { start: "2026-11-05", tokens: 12_000_000_000 },
      { start: "2026-11-06", tokens: 140_000_000_000 },
    ],
    updatedAt,
  },
}
const thinkingMachines = {
  lab: { id: "thinkingmachines", name: "Thinking Machines", models: [{}, {}, {}] },
  stats: { totals: { tokens: 357_961_076_097 }, usage: [{ start: "2026-11-05", tokens: 12_000_000_000 }], updatedAt },
}

describe("og.png paths", () => {
  test("lab and model pages have an og image path", () => {
    expect(parsePath("/data/thinkingmachines/og.png")).toEqual({
      target: { kind: "lab", lab: "thinkingmachines" },
      extension: "/og.png",
      format: "og",
    })
    expect(parsePath("/data/thinkingmachines/inkling-2-small/og.png")).toEqual({
      target: { kind: "model", lab: "thinkingmachines", model: "inkling-2-small" },
      extension: "/og.png",
      format: "og",
    })
  })

  test("other pages and assets have none", () => {
    expect(parsePath("/data/og.png")).toBeUndefined()
    expect(parsePath("/data/compare/a/b/og.png")).toBeUndefined()
    expect(parsePath("/data/banner.png/og.png")).toBeUndefined()
    expect(parsePath("/data/thinkingmachines/inkling-2-small/extra/og.png")).toBeUndefined()
  })
})

describe("cards", () => {
  test("a ranked model shows its lab, rank and tokens", () => {
    const card = modelOgCard(inkling)
    expect(card).toMatchObject({
      kind: "model",
      name: "Inkling 2 Small",
      lab: { name: "Thinking Machines", icon: "thinkingmachines" },
      rank: 20,
      tokens: 357_956_989_789,
    })
    // The daily series starts at the first day with usage, for a chart design.
    expect(card?.days).toEqual([
      { date: "2026-11-05", tokens: 12_000_000_000 },
      { date: "2026-11-06", tokens: 140_000_000_000 },
    ])
    expect(card && ogImageAlt(card)).toBe(
      "Inkling 2 Small by Thinking Machines on Romacode Data, ranked #20 last week with 358B tokens in the last 2 months.",
    )
  })

  test("a lab with a provider icon gets it", () => {
    const card = modelOgCard({
      ...inkling,
      path: "/data/nvidia/nemotron-3-5-lightning",
      catalog: { entry: { name: "Nemotron 3.5 Lightning 30B A3B", lab: "nvidia" }, labs },
    })
    expect(card?.kind === "model" && card.lab).toEqual({ name: "NVIDIA", icon: "nvidia" })
  })

  test("an unranked model with usage drops the rank", () => {
    const card = modelOgCard({ ...inkling, stats: { ...inkling.stats, rank: null } })
    expect(card && ogImageAlt(card)).toBe(
      "Inkling 2 Small by Thinking Machines on Romacode Data, with 358B tokens in the last 2 months.",
    )
  })

  test("a model before its first usage shows only its name and lab", () => {
    const card = modelOgCard({ ...inkling, stats: null })
    expect(card).toMatchObject({ rank: null, tokens: 0, days: [], updatedAt: null })
    expect(card && ogImageAlt(card)).toBe("Inkling 2 Small by Thinking Machines on Romacode Data.")
  })

  test("a stealth model has no lab line", () => {
    const card = modelOgCard({
      path: "/data/unknown/iceman",
      catalog: { entry: null, labs },
      stats: { ...inkling.stats, model: "iceman", provider: "unknown", rank: 3 },
    })
    expect(card).toMatchObject({ name: "iceman", lab: null })
    expect(card && ogImageAlt(card)).toStartWith("iceman on Romacode Data, ranked #3")
  })

  test("a page that doesn't exist has no card", () => {
    expect(modelOgCard({ ...inkling, catalog: { entry: null, labs }, stats: null })).toBeUndefined()
    expect(labOgCard({ lab: null, stats: null })).toBeUndefined()
  })

  test("a lab shows its tokens and model count", () => {
    const card = labOgCard(thinkingMachines)
    expect(card).toMatchObject({ kind: "lab", path: "/data/thinkingmachines", name: "Thinking Machines", models: 3 })
    expect(card && ogImageAlt(card)).toBe(
      "Thinking Machines on Romacode Data, with 358B tokens in the last 2 months across 3 models.",
    )
    const unused = labOgCard({ ...thinkingMachines, stats: null })
    expect(unused && ogImageAlt(unused)).toBe("Thinking Machines on Romacode Data, with 3 models.")
  })
})

describe("image URL", () => {
  const card = modelOgCard(inkling)!

  test("is the English page's og.png with a version", () => {
    expect(ogImageUrl(card)).toBe(
      `https://github.com/reddata997327/romacode/data/thinkingmachines/inkling-2-small/og.png?v=${ogVersion(card)}`,
    )
    expect(ogVersion(card)).toMatch(/^[0-9a-f]{8}$/)
  })

  test("changes when the card shows something new, or the day changes", () => {
    const version = ogVersion(card)
    expect(ogVersion({ ...car"#;
