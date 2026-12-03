//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-runner-message.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Message, Media, TextPart } from "@romacode/ai/effect"
//   import { Model } from "@romacode/core/model"
//   import { Provider } from "@romacode/core/provider"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { AgentAttachment, Base64, FileAttachment, SkillAttachment } from "@romacode/schema/prompt"
//   import { Skill } from "@romacode/schema/skill"
//   import { toLLMMessages } from "@romacode/core/session/runner/to-llm-message"
//   import { Agent } from "@romacode/core/agent"
//   import { Shell } from "@romacode/schema/shell"
//   import { Location } from "@romacode/schema/location"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { DateTime } from "effect"
//   import path from "path"
//   import { pathToFileURL } from "url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const created = DateTime.makeUnsafe(0)
const id = (value: string) => SessionMessage.ID.make(`msg_${value}`)
const model = Model.Ref.make({ id: Model.ID.make("model"), providerID: Provider.ID.make("provider") })
const build = Agent.defaultID

describe("toLLMMessages", () => {
  test("background user shells enter model context only through their completion notification", () => {
    const shell = SessionMessage.Shell.make({
      id: id("background-shell"),
      type: "shell",
      shellID: Shell.ID.make("sh_background"),
      status: "running",
      command: "pwd",
      metadata: { background: true },
      time: { created },
    })
    const notification = SessionMessage.Synthetic.make({
      id: id("shell-completion"),
      type: "synthetic",
      text: "User shell pwd completed: /project",
      metadata: { source: "shell", shellID: shell.shellID, state: "completed" },
      time: { created },
    })

    expect(toLLMMessages([shell], model)).toEqual([])
    const completed = SessionMessage.Shell.make({
      ...shell,
      status: "exited",
      exit: 0,
      output: { output: "/project", cursor: 8, size: 8, truncated: false },
      time: { created, completed: created },
    })
    expect(toLLMMessages([completed], model)).toEqual([])
    expect(toLLMMessages([completed, notification], model)).toEqual([
      Message.make({ id: notification.id, role: "user", content: notification.text }),
    ])
  })

  test("omits empty assistant turns", () => {
    const assistant = (value: string, content: SessionMessage.Assistant["content"]) =>
      SessionMessage.Assistant.make({
        id: id(value),
        type: "assistant",
        agent: build,
        model: { id: Model.ID.make("model"), providerID: Provider.ID.make("provider") },
        content,
        finish: "stop",
        time: { created, completed: created },
      })
    const messages = toLLMMessages(
      [
        assistant("empty", []),
        assistant("empty-text", [SessionMessage.AssistantText.make({ type: "text", text: "" })]),
        assistant("empty-reasoning", [SessionMessage.AssistantReasoning.make({ type: "reasoning", text: "" })]),
        assistant("text", [SessionMessage.AssistantText.make({ type: "text", text: "Partial" })]),
        assistant("reasoning", [
          SessionMessage.AssistantReasoning.make({
            type: "reasoning",
            text: "",
            native: { signature: "sig_1" },
          }),
        ]),
      ],
      model,
    )

    expect(messages.map((message) => message.id)).toEqual([id("text"), id("reasoning")])
  })

  test("maps every top-level Session message type", () => {
    const file = FileAttachment.make({
      data: Base64.make("aGVsbG8="),
      mime: "image/png",
      source: { type: "inline" },
      name: "hello.png",
    })
    const messages = toLLMMessages(
      [
        SessionMessage.AgentSelected.make({
          id: id("agent"),
          type: "agent-switched",
          agent: build,
          time: { created },
        }),
        SessionMessage.ModelSelected.make({
          id: id("model"),
          type: "model-switched",
          model: { id: Model.ID.make("model"), providerID: Provider.ID.make("provider") },
          time: { created },
        }),
        SessionMessage.LocationSwitched.make({
          id: id("location"),
          type: "location-switched",
          location: Location.Ref.make({ directory: AbsolutePath.make("/destination") }),
          previous: {
            location: Location.Ref.make({ directory: AbsolutePath.make("/project") }),
          },
          time: { created },
        }),
        SessionMessage.System.make({
          id: id("system"),
          type: "system",
          text: "Updated context\n\nOther context",
          time: { created },
        }),
        SessionMessage.User.make({
          id: id("user"),
          type: "user",
          text: "Inspect this image",
          files: [file],
          agents: [AgentAttachment.make({ name: "build" })],
          time: { created },
        }),
        SessionMessage.Synthetic.make({
          id: id("synthetic"),
          type: "synthetic",
          text: "Synthetic context",
          time: { created },
        }),
        SessionMessage.Shell.make({
          id: id("shell"),
          type: "shell",
          shellID: Shell.ID.make("sh_test"),
          status: "exited",
          command: "pwd",
          exit: 0,
          output: { output: "/project", cursor: 8, size: 8, truncated: false },
          time: { created, completed: created },
        }),
        SessionMessage.Compaction.make({
          id: id("compaction"),
          type: "compaction",
          status: "completed",
          reason: "auto",
          summary: "Earlier work",
          metadata: { recent: "Recent work" },
          time: { created },
        }),
      ],
      model,
    )

    expect(messages.map((message) => message.role)).toEqual(["user", "system", "user", "user", "user", "user"])
    expect(messages[0]).toEqual(
      Message.make({
        id: id("location"),
        role: "user",
        content: "The working directory has been changed to /destination.",
      }),
    )
    expect(messages[1]).toEqual(Message.system("Updated context\n\nOther context"))
    expect(messages[2]).toEqual(
      Message.make({
        id: id("user"),
        role: "user",
        content: [
          { type: "text", text: "Inspect this image" },
          { type: "media", media: Media.base64("aGVsbG8=", "image/png"), filename: "hello.png" },
        ],
      }),
    )
    expect(messages.slice(3).map((message) => message.content)).toEqual([
      [{ type: "text", text: "Synthetic context" }],
      [
        {
          type: "text",
          text: "The following shell command was executed by the user:\n\nCommand:\npwd\n\nOutput:\n/project",
        },
      ],
      [
        {
          type: "text",
          text: `<conversation-checkpoint>
The following is a sum"#;
