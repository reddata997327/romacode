//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/lib/tools.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import type { SessionRequestKind } from "@romacode/plugin/effect/session"
//   import { Effect } from "effect"
//   import type { ClaudeAgentLanguageModel } from "@romacode/core/plugin/provider/claude-agent/language-model/claude-agent-language-model"
//   import { RequestKind } from "@romacode/core/plugin/provider/claude-agent/language-model/request-kind"
//   import { TestSessions } from "./sessions"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolsItem {
    pub type: String,
    pub name: String,
    pub description: String,
    pub inputSchema: String,
}

pub fn tools() -> Vec<ToolsItem> {
    vec![
        ToolsItem { type: "function", name: "lookup", description: "Look up a fixture marker by key.", inputSchema: "{\"type\": \"object\", \"properties\": {\"key\": {\"type\": \"string\", \"enum\": [\"a\", \"b\"]}}, \"required\": [\"key\"], \"additionalProperties\": false}" },
        ToolsItem { type: "function", name: "confirm", description: "Confirm the two looked-up markers and get the final marker.", inputSchema: "{\"type\": \"object\", \"properties\": {\"markers\": {\"type\": \"array\", \"items\": {\"type\": \"string\"}}}, \"required\": [\"markers\"], \"additionalProperties\": false}" },
    ]
}
pub const prompt_SOURCE: &str = r#"() =>
  TestSessions.prompt(
    "Call lookup twice in a single response, once with key a and once with key b. After both results, call confirm with those two markers. Then reply only with the final marker returned by confirm.",
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const step_SOURCE: &str = r#"Effect.fn(function* (
  model: ClaudeAgentLanguageModel.Model,
  prompt: LanguageModelV3Prompt,
  offered = tools,
  kind: SessionRequestKind = "primary",
  providerOptions?: LanguageModelV3CallOptions["providerOptions"],
) {
  const result = yield* Effect.promise(() =>
    model.doStream({
      prompt,
      tools: offered,
      headers: { [RequestKind.SESSION_HEADER]: "session-a", [RequestKind.HEADER]: kind },
      providerOptions,
    }),
  )
  const parts = yield* Effect.tryPromise(() => TestSessions.collect(result.stream))
  const error = parts.find((part) => part.type === "error")
  if (error) throw error.error
  return parts
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn append(_prompt: LanguageModelV3Prompt, _parts: Vec<String /* readonly LanguageModelV3StreamPart */>, _result: String /* (name: string, input: any) => LanguageModelV3ToolResultPart["output"] */, _providerOptions: String /* LanguageModelV3ToolResultPart["providerOptions"] */) {
    // const content: Extract<LanguageModelV3Prompt[number], { role: "assistant" }>["content"] = []
    //   const outputs: LanguageModelV3ToolResultPart[] = []
    //   for (const part of parts) {
    //     if (part.type === "text-delta") content.push({ type: "text", text: part.delta })
    //     if (part.type === "tool-call") {
    //       const input = JSON.parse(part.input)
    //       content.push({ type: "tool-call", toolCallId: part.toolCallId, toolName: part.toolName, input })
    //       outputs.push({
    //         type: "tool-result",
    //         toolCallId: part.toolCallId,
    //         toolName: part.toolName,
    //         output: result(part.toolName, input),
    //         providerOptions,
    //       })
    //     }
    //   }
    //   prompt.push({ role: "assistant", content })
    //   if (outputs.length) prompt.push({ role: "tool", content: outputs })
}
// Original TypeScript signature (returns LanguageModelV3ToolResultPart["output"]).
pub fn output(_name: String, _input: String) {
    // return { type: "text", value: name === "confirm" ? "COPPER-OTTER" : input.key === "a" ? "LILAC-HERON" : "LEMON-IBIS" }
}
