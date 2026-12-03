//! Rust counterpart of the TypeScript module `romacode/packages/core/test/codemode/catalog.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { CodeModeCatalog } from "@romacode/core/codemode/catalog"
//   import { CodeModeInstructions } from "@romacode/core/codemode/instructions"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const entry = (path: string, description: string, signature?: string, pinned = false): CodeModeCatalog.Tool => ({
  type: "tool",
  name: path,
  description,
  signature: signature ?? `tools.${path}({\n  q: string,\n}): Promise<string>`,
  pinned,
})

const lookup = entry(
  "orders.lookup",
  "Look up an order by ID",
  "tools.orders.lookup({\n  id: string,\n}): Promise<{\n  id: string,\n  status: string,\n}>",
)

const render = (tools: CodeModeCatalog.Inventory["tools"], budget?: number) =>
  CodeModeInstructions.render(CodeModeCatalog.summarize({ tools }, budget === undefined ? {} : { budget }))

const update = (
  previous: CodeModeCatalog.Inventory["tools"],
  current: CodeModeCatalog.Inventory["tools"],
  budget?: number,
) =>
  CodeModeInstructions.update(
    CodeModeCatalog.summarize({ tools: previous }, budget === undefined ? {} : { budget }),
    CodeModeCatalog.summarize({ tools: current }, budget === undefined ? {} : { budget }),
    CodeModeCatalog.lookup({ tools: current }),
  )

const shown = (catalog: CodeModeCatalog.Summary) =>
  catalog.namespaces.reduce((total, namespace) => total + namespace.entries.length, 0)

describe("CodeModeCatalog.summarize", () => {
  test("retains namespace inventory without retaining tools outside the inline budget", () => {
    const catalog = CodeModeCatalog.summarize(
      { tools: Array.from({ length: 10_000 }, (_, index) => entry(`bulk.tool${index}`, `Tool ${index}`)) },
      { budget: 0 },
    )
    expect(catalog.total).toBe(10_000)
    expect(catalog.namespaces).toHaveLength(1)
    expect(catalog.namespaces[0]?.tools).toHaveLength(10_000)
    expect(catalog.namespaces[0]?.entries).toEqual([])
  })

  test("retains every namespace when no full tool listing fits", () => {
    const catalog = CodeModeCatalog.summarize(
      { tools: [entry("alpha.one", "One"), entry("beta.two", "Two"), entry("gamma.three", "Three")] },
      { budget: 0 },
    )
    expect(catalog.namespaces.map((namespace) => namespace.name)).toEqual(["alpha", "beta", "gamma"])
    expect(catalog.namespaces.every((namespace) => namespace.entries.length === 0)).toBe(true)
  })

  test("always retains pinned tools beyond the inline budget", () => {
    const pinned = [entry("alpha.first", "First", undefined, true), entry("beta.second", "Second", undefined, true)]
    const catalog = CodeModeCatalog.summarize(
      { tools: [...pinned, entry("alpha.unpinned", "Unpinned")] },
      { budget: 0 },
    )

    expect(shown(catalog)).toBe(2)
    expect(catalog.namespaces.flatMap((namespace) => namespace.entries.map((item) => item.path))).toEqual([
      "alpha.first",
      "beta.second",
    ])
  })

  test("spends the budget remaining after pinned tools on unpinned tools", () => {
    const pinned = entry("alpha.pinned", "Pinned", undefined, true)
    const unpinned = entry("beta.unpinned", "Unpinned")
    const pinCost = Math.round(`  - ${pinned.signature} // Pinned`.length / 4)
    const unpinnedCost = Math.round(`  - ${unpinned.signature} // Unpinned`.length / 4)
    const namespaceCost = [
      { name: "alpha", tools: ["alpha.pinned"], entries: [] },
      { name: "beta", tools: ["beta.unpinned"], entries: [] },
    ].reduce((total, namespace) => total + Math.round(CodeModeCatalog.namespaceLine(namespace).length / 4), 0)

    expect(
      shown(
        CodeModeCatalog.summarize({ tools: [pinned, unpinned] }, { budget: namespaceCost + pinCost + unpinnedCost }),
      ),
    ).toBe(2)
    expect(
      shown(
        CodeModeCatalog.summarize(
          { tools: [pinned, unpinned] },
          { budget: namespaceCost + pinCost + unpinnedCost - 1 },
        ),
      ),
    ).toBe(1)
  })

  test("retains only the rendered portion of inline descriptions", () => {
    const catalog = CodeModeCatalog.summarize({
      tools: [entry("alpha.one", `Summary\n${"detail".repeat(10_000)}`)],
    })
    expect(catalog.namespaces[0]?.entries[0]?.line).toEndWith("// Summary")
  })

  test("limits inline descriptions to 2,000 characters", () => {
    const listing = CodeModeCatalog.lookup({ tools: [entry("alpha.one", "x".repeat(2_001))] })
    const description = listing("alpha.one")?.line.split(" // ")[1]
    expect(description).toHaveLength(2_000)
    expect(description).toEndWith("...")
  })

  test("shows pinned tools' full descriptions", () => {
    const tool = entry("alpha.one", `Summary  \n\n  indented ${"x".repeat(2_001)}\nLast\n`, undefined, true)
    expect(CodeModeCatalog.summarize({ tools: [tool] }, { budget: 0 }).namespaces[0]?.entries[0]?.line).toBe(
      `  - ${tool.signature} // Summary\n    //\n    //   indented ${"x".repeat(2_001)}\n    // Last`,
    )
  })

  test("always retains namespace descriptions and charges them before tool listings", () => {
    const tool = entry("alpha.one", "One")
    const listingCost = Math.round(`  - ${tool.signature} // One`.length / 4)
    const namespaceCost = Math.round(
      CodeModeCatalog.namespaceLine({ name: "alpha", tools: ["alpha.one"], entries: [] }).length / 4,
    )
    const description = "A namespace description that stays visible beyond the available tool budget"
    const namespace = { type: "namespace" as const, name: "alpha", description, tools: [tool] }

    expect(shown(CodeModeCatalog.summarize({ tools: [tool] }, { budget: namespaceCost + listingCost }))).toBe(1)
    const catalog = CodeModeCatalog.summarize({ tools: [namespace] }, { budget: namespaceCost + listingCost })
    expect(shown(catalog)).toBe(0)
    expect(catalog.namespaces[0]?.description).toBe(description)
    expect(CodeModeInstructions.render(catalog)).toContain(`- alpha (1 tool, none shown) // ${description}`)
  })

  test("selects tools in path order, whatever their cost", () => {
    const costly = entry("alpha.a", "A", `tools.alpha.a({\n  ${"long".repeat(40)}: string,\n}): Promise<string>`)
    const catalog = CodeModeCatalog.summarize({ tools: [entry("alpha.b", "B"), costly] }, { budget: 70 })
    expect(catalog.namespaces[0]?.entries"#;
