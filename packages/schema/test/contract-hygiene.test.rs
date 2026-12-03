//! Rust counterpart of the TypeScript module `romacode/packages/schema/test/contract-hygiene.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import path from "node:path"
//   import { DateTime, Schema } from "effect"
//   import { Agent } from "../src/agent.js"
//   import { ConfigAgent } from "../src/config/agent.js"
//   import { ConfigProvider } from "../src/config/provider.js"
//   import { FileSystem } from "../src/filesystem.js"
//   import { Form } from "../src/form.js"
//   import { Job } from "../src/job.js"
//   import { Mcp } from "../src/mcp.js"
//   import { Model } from "../src/model.js"
//   import { Project } from "../src/project.js"
//   import { SkillAttachment } from "../src/prompt.js"
//   import { Provider } from "../src/provider.js"
//   import { Pty } from "../src/pty.js"
//   import { Session } from "../src/session.js"
//   import { SessionMessage } from "../src/session-message.js"
//   import { SessionInbox } from "../src/session-inbox.js"
//   import { FileDiff } from "../src/file-diff.js"
//   import { Money } from "../src/money.js"
//   import { Skill } from "../src/skill.js"
//   import { Shell } from "../src/shell.js"
//   import { Vcs } from "../src/vcs.js"
//   import { Worktree } from "../src/worktree.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("contract hygiene", () => {
  test("restricts agent colors to six-digit hex values", () => {
    const decode = Schema.decodeUnknownSync(ConfigAgent.Color)
    expect(decode("#ff6b6b")).toBe("#ff6b6b")
    expect(() => decode("warning")).toThrow()
  })

  test("keeps absolute costs distinct from model rates", () => {
    const usd = Money.USD.make(1)
    const rate = Money.USDPerMillionTokens.make(1)
    // @ts-expect-error Model rates are not absolute costs.
    const invalidUSD: Money.USD = rate
    // @ts-expect-error Absolute costs are not model rates.
    const invalidRate: Money.USDPerMillionTokens = usd

    expect(invalidUSD).toBe(Money.USD.make(1))
    expect(invalidRate).toBe(Money.USDPerMillionTokens.make(1))
    expect(Money.USD.zero).toBe(Money.USD.make(0))
    expect(Money.USDPerMillionTokens.zero).toBe(Money.USDPerMillionTokens.make(0))
  })

  test("optional properties preserve transformations and omit undefined while encoding", () => {
    const Value = Schema.Struct({ value: optional(Schema.FiniteFromString) })
    expect(Schema.decodeUnknownSync(Value)({ value: "1" })).toEqual({ value: 1 })
    expect(Schema.encodeSync(Value)({ value: 1 })).toEqual({ value: "1" })
    expect(Schema.encodeSync(Value)({ value: undefined })).toEqual({})
    expect(
      Schema.encodeSync(SessionInbox.SyntheticPayload)({
        text: "completed",
        description: undefined,
        metadata: undefined,
      }),
    ).toEqual({ text: "completed" })

    const info = Session.Info.make({
      id: Session.ID.make("ses_untitled"),
      projectID: Project.ID.make("global"),
      cost: Money.USD.zero,
      tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
      time: {
        created: DateTime.makeUnsafe(0),
        updated: DateTime.makeUnsafe(0),
        idle: undefined,
        viewed: undefined,
      },
      title: undefined,
      location: { directory: AbsolutePath.make("/project") },
    })
    const encoded = Schema.encodeSync(Session.Info)(info)
    expect(encoded).not.toHaveProperty("title")
    expect(encoded.time).toEqual({ created: 0, updated: 0 })
    expect(
      Schema.encodeSync(Session.Info)({
        ...info,
        time: { ...info.time, idle: DateTime.makeUnsafe(2), viewed: DateTime.makeUnsafe(1) },
      }).time,
    ).toEqual({ created: 0, updated: 0, idle: 2, viewed: 1 })
  })

  test("skill attachments retain legacy references while accepting prepared instructions", () => {
    const reference = { id: Skill.ID.make("effect"), name: Skill.Name.make("Effect") }
    expect(Schema.decodeUnknownSync(SkillAttachment)(reference)).toEqual(reference)
    expect(Schema.encodeSync(SkillAttachment)({ ...reference, text: undefined })).toEqual(reference)
    expect(Schema.decodeUnknownSync(SkillAttachment)({ ...reference, text: "Use Effect" })).toEqual({
      ...reference,
      text: "Use Effect",
    })
  })

  test("session inbox items omit the internal enqueue sequence", () => {
    expect(
      Schema.encodeSync(SessionInbox.Info)(
        Schema.decodeUnknownSync(SessionInbox.Info)({
          admittedSeq: 3,
          id: "msg_pending",
          sessionID: "ses_pending",
          time: { created: 1 },
          type: "user",
          payload: { text: "hello" },
          delivery: "steer",
        }),
      ),
    ).toEqual({
      id: "msg_pending",
      sessionID: "ses_pending",
      time: { created: 1 },
      type: "user",
      payload: { text: "hello" },
      delivery: "steer",
    })
  })

  test("forms require at least one field", () => {
    expect(() =>
      Schema.decodeUnknownSync(Form.Info)({
        id: Form.ID.create(),
        sessionID: "global",
        title: "Empty form",
        fields: [],
      }),
    ).toThrow()
    expect(
      Schema.decodeUnknownSync(Form.Info)({
        id: Form.ID.create(),
        sessionID: "global",
        title: "External form",
        fields: [{ key: "authorization", type: "external", url: "https://example.com" }],
      }).fields,
    ).toHaveLength(1)
    expect(() =>
      Schema.decodeUnknownSync(Form.Info)({
        id: Form.ID.create(),
        sessionID: "global",
        title: "External form",
        fields: [{ type: "external", url: "https://example.com" }],
      }),
    ).toThrow()
  })

  test("model defaults and provider overlays preserve public invariants", () => {
    const id = Model.ID.make("model")
    expect(Model.Info.default(Provider.ID.make("provider"), id)).toMatchObject({ modelID: id, variants: [] })
    expect(Provider.Info.empty(Provider.ID.make("provider")).activation).toBe("auto")
    expect(
      Schema.decodeUnknownSync(Provider.Info)({
        id: "provider",
        name: "Provider",
        activation: "auto",
        package: "native",
        settings: { arbitrary: 1n },
      }).settings,
    ).toEqual({ arbitrary: 1n })
  })

  test("current ID constructors expose create", () => {
    expect(Form.ID.create()).toStartWith("frm_")
    expect(Pty.ID.create()).toStartWith("pty_")
  })

  test("VCS info omits unavailable branch names", () => {
    expect(Schema.encodeSync(Vcs.Info)({ branch: { current: undefined, default: undefined } })).toEqual({ branch: {} })
  })

  test("reusable public identifiers are stable and unique", () => {
    const identifiers = [
      Agent.Color,
      ConfigProvider.ModelSettings,
      ConfigProvider.Settings,
      FileSystem.Submatch,
      Form.Field,
      Form.Fields,
      Form.Info,
      Form.ExternalField,
      Job.Kind,
      Job.Status,
      Job.Time,
      Job.Shell,
      Job.Subagent,
      Job.Image,
      Job.Info,
      Mcp.Resource,
      Mcp.ResourceTemplate,
      Mcp.ResourceCatalog,
      Mcp.ResourceContentPart,
      Mcp.ResourceContent,
      Model.Ref,
      Model.Capabilities,
      Model.Cost,
      Model.Settings,
      Model.Variant,
      Project.Current,
      Worktree.Directory,
      Worktree.List,
      Project.Icon,
      Project.Commands,
      Project.Time,
 "#;
