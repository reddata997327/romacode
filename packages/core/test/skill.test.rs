//! Rust counterpart of the TypeScript module `romacode/packages/core/test/skill.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Deferred, Effect, Fiber, Layer, Stream } from "effect"
//   import { Agent } from "@romacode/core/agent"
//   import { PermissionPolicy } from "@romacode/core/permission/policy"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Document, Event } from "@romacode/schema/config"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Skill } from "@romacode/core/skill"
//   import { SkillInstructions } from "@romacode/core/skill/instructions"
//   import { waitUntil } from "./lib/eventually"
//   import { testEffect } from "./lib/effect"
//   import { readInitial } from "./lib/instructions"
//   import { registerIntegrationPolicy, setOrganizationPolicy } from "./fixture/policy"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const configLayer = Config.testLayer()
const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Skill.node, SkillInstructions.node, Agent.node, Bus.node, FSUtil.node]), [
    Config.node.replace(configLayer),
  ]).pipe(Layer.provideMerge(configLayer)),
)

const info = (id: string, description: string) =>
  Skill.Info.make({
    id: Skill.ID.make(id),
    name: Skill.Name.make(id),
    description,
    path: AbsolutePath.make(`/skills/${id}/SKILL.md`),
    content: `# ${id}`,
  })

const file = (value: string) => {
  const parsed = Skill.parseFilePath(value)
  if (!parsed) throw new Error(`unsafe test path: ${value}`)
  return parsed
}

describe("Skill.parseAddress", () => {
  test("parses skill:// paths into an ID, a file and the canonical URI", () => {
    const address = Skill.parseAddress("skill://docs:pdf/references/FORMS.md")
    expect(address?.id).toBe(Skill.ID.make("docs:pdf"))
    expect(String(address?.file)).toBe("references/FORMS.md")
    expect(address?.uri).toBe("skill://docs:pdf/references/FORMS.md")
    expect(Skill.parseAddress("skill://docs:pdf/references/")?.uri).toBe("skill://docs:pdf/references")
    expect(Skill.parseAddress("skill://docs:pdf/")?.uri).toBe("skill://docs:pdf")
    const folder = Skill.parseAddress("skill://docs:pdf")
    expect(folder?.file).toBeUndefined()
    expect(folder?.uri).toBe("skill://docs:pdf")
  })

  test("refuses anything that isn't a safe skill:// path", () => {
    for (const value of [
      "/skills/pdf/SKILL.md",
      "skill://",
      "skill://../x",
      "skill://pdf/../secret",
      "skill://pdf/a\\b",
    ])
      expect(Skill.parseAddress(value)).toBeUndefined()
  })
})

describe("Skill.parseFilePath", () => {
  test("accepts paths inside a skill's folder and nothing else", () => {
    expect(String(Skill.parseFilePath("references/FORMS.md"))).toBe("references/FORMS.md")
    for (const value of [
      "",
      ".",
      "../secret",
      "a/../../b",
      "%2e%2e/x",
      "a#b",
      "a?b",
      "/etc/passwd",
      "C:\\x",
      "https://x/y",
      "a\\b",
    ])
      expect(Skill.parseFilePath(value)).toBeUndefined()
  })
})

describe("Skill", () => {
  it.live("hides and refuses denied skills while organization policy overrides local allows", () =>
    Effect.gen(function* () {
      const skills = yield* Skill.Service
      const config = yield* Config.Test
      const bus = yield* Bus.Service
      yield* skills.transform((editor) => {
        editor.add(info("team:review", "Review"))
        editor.add(info("deploy", "Deploy"))
      })
      yield* config.setEntries([
        new Document({
          type: "document",
          info: {
            policies: [{ action: "skill.use", resource: "*", effect: "allow" }],
          },
        }),
      ])
      yield* setOrganizationPolicy([
        { action: "skill.use", resource: "*", effect: "deny" },
        { action: "skill.use", resource: "team:review", effect: "allow" },
      ])
      yield* registerIntegrationPolicy({ skill: skills, events: bus.subscribe() })
      expect(yield* skills.list()).toEqual([info("team:review", "Review")])
      expect(yield* skills.get(Skill.ID.make("deploy"))).toBeUndefined()
      expect(yield* skills.get(Skill.ID.make("team:review"))).toEqual(info("team:review", "Review"))
      const instructions = yield* SkillInstructions.Service
      const guidance = yield* instructions.load(PermissionPolicy.empty).pipe(Effect.flatMap(readInitial))
      expect(guidance.text).toContain("<id>team:review</id>")
      expect(guidance.text).not.toContain("deploy")

      yield* setOrganizationPolicy([{ action: "skill.use", resource: "team:review", effect: "deny" }])
      yield* bus.publish(Event.Updated, {})
      yield* waitUntil(skills.get(Skill.ID.make("team:review")).pipe(Effect.map((skill) => skill === undefined)))
      expect(yield* skills.get(Skill.ID.make("team:review"))).toBeUndefined()
      expect(yield* skills.list()).toEqual([info("deploy", "Deploy")])
      yield* setOrganizationPolicy(undefined)
      yield* bus.publish(Event.Updated, {})
      yield* waitUntil(skills.list().pipe(Effect.map((skills) => skills.length === 2)))
      expect(yield* skills.list()).toHaveLength(2)
    }),
  )

  it.live("applies configuration precedence to skills without changing their registered values", () =>
    Effect.gen(function* () {
      const skills = yield* Skill.Service
      const config = yield* Config.Test
      yield* skills.transform((editor) => editor.add(info("review", "Review")))
      yield* config.setEntries([
        new Document({
          type: "document",
          info: { policies: [{ action: "skill.use", resource: "*", effect: "deny" }] },
        }),
        new Document({
          type: "document",
          info: {
            policies: [{ action: "skill.use", resource: "review", effect: "allow" }],
          },
        }),
      ])
      const bus = yield* Bus.Service
      yield* registerIntegrationPolicy({ skill: skills, events: bus.subscribe() })
      expect(yield* skills.list()).toEqual([])
      expect(yield* skills.get(Skill.ID.make("review"))).toBeUndefined()
      yield* config.setEntries([])
      yield* bus.publish(Event.Updated, {})
      yield* waitUntil(skills.get(Skill.ID.make("review")).pipe(Effect.map((skill) => skill !== undefined)))
      expect(yield* skills.get(Skill.ID.make("review"))).toEqual(info("review", "Review"))
    }),
  )

  it.live("publishes catalog updates when organization policy changes", () =>
    Effect.gen(function* () {
      const skills = yield* Skill.Service
      const bus = yield* Bus.Service
      yield* skills.transform((editor) => editor.add(info("review", "Review")))
      yield* registerIntegrationPolicy({ skill: skills, events: bus.subscribe() })
      const updated = yield* Deferred.make<Skill.Info[]>()
      yield* bus.subscribe(Skill.Event.Updated).pipe(
        Stream.runForEach(() => skills.list().pipe(Effect.flatMap((values) => Deferred.succeed(updat"#;
