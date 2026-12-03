//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/tool-runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import {
//   import { compiled, project, type Tool } from "./tool.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolSettlement {
    pub result: ToolResultValueType,
    pub output: Option<ToolOutputType>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DispatchResult {
    pub events: String /* ReadonlyArray<StreamEvent> */,
}
pub const dispatch_SOURCE: &str = r#"(tools: ReadonlyArray<Tool>, call: ToolCallPart): Effect.Effect<DispatchResult> => {
  const name = call.namespace === undefined ? call.name : `${call.namespace}.${call.name}`
  const tool = tools.find((item) => item.name === name)
  if (!tool)
    return Effect.succeed(
      result(call, {
        type: "error",
        value: `No tool named "${name}" is currently available. Please use a tool from the available tool list.`,
      }),
    )
  if (!tool.execute)
    return Effect.succeed(result(call, { type: "error", value: `Tool has no execute handler: ${name}` }))

  return decodeAndExecute(tool, call).pipe(
    Effect.map((value) => result(call, value)),
    Effect.catchTag("Tool.Error", (failure) => Effect.succeed(result(call, { type: "error", value: failure.message }))),
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PendingCall {
    pub call: ToolCallPart,
    pub error: Option<String>,
}
pub const runTools_SOURCE: &str = r#"(tools: ReadonlyArray<Tool>, calls: ReadonlyArray<PendingCall>) =>
  Effect.forEach(
    calls,
    (item) =>
      item.error === undefined
        ? dispatch(tools, item.call)
        : Effect.succeed(result(item.call, { type: "error", value: item.error })),
    { concurrency: "unbounded" },
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ToolRuntime_SOURCE: &str = r#"{ dispatch }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const isToolResultValue = Schema.is(ToolResultValue)





/** Execute one canonical tool call without owning provider IO or continuation. */
/** A call the loop answers before the next step. With `error`, it is not run and the model gets the error back. */


/** Run a step's tool calls concurrently, with results in call order. */
const decodeAndExecute = (tool: Tool, call: ToolCallPart): Effect.Effect<ToolSettlement, ToolFailure> => {
  const codecs = compiled(tool)
  return codecs.decode(call.input).pipe(
    Effect.mapError((error) => new ToolFailure({ message: `Invalid tool input: ${error.message}` })),
    Effect.flatMap((decoded) =>
      tool.execute!(decoded, {
        id: call.id,
        name: call.name,
        namespace: call.namespace,
      }).pipe(
        Effect.flatMap((value) =>
          codecs.encode(value).pipe(
            Effect.mapError(
              (error) =>
                new ToolFailure({
                  message: `Tool returned an invalid value for its output schema: ${error.message}`,
                }),
            ),
          ),
        ),
        Effect.map((encoded) => {
          if (codecs.legacyResult && isToolResultValue(encoded))
            return { result: encoded, output: ToolOutput.fromResultValue(encoded) }
          const output = project(tool, decoded, call.id, encoded)
          const result = ToolOutput.toResultValue(output)
          return result.type === "error" ? { result } : { result, output }
        }),
      ),
    ),
  )
}

const result = (call: ToolCallPart, value: ToolResultValueType | ToolSettlement): DispatchResult => {
  const settlement = isToolResultValue(value) ? { result: value } : value
  return {
    result: settlement.result,
    output: settlement.output,
    events: [
      StreamEvent.toolResult({
        id: call.id,
        name: call.name,
        namespace: call.namespace,
        result: settlement.result,
        output: settlement.output,
        providerMetadata: call.providerMetadata,
      }),
    ],
  }
}"#;
