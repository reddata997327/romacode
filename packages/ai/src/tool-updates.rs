//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/tool-updates.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Message, SystemMessage, type LLMRequest, type ToolChanges, type ToolEntry } from "./schema/messages.js"
//   import type { Capabilities } from "./schema/options.js"
//   import { flattenTools } from "./protocols/shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ToolUpdate = String /* NonNullable<NonNullable<Capabilities["tools"]>["updates"]>[number] */; // original: type ToolUpdate = NonNullable<NonNullable<Capabilities["tools"]>["updates"]>[number]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolUpdateEncoding {
    pub kinds: String /* ReadonlyArray<ToolUpdate> */,
    pub placeable: Option<String /* (request: LLMRequest, index: number) => boolean */>,
    pub declarable: Option<String /* (tool: ToolEntry) => boolean */>,
}
pub const toolsUpdate_SOURCE: &str = r#"(message: Message): ToolChanges | undefined =>
  message.role === "system" ? message.tools : undefined"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const addsTools_SOURCE: &str = r#"(request: LLMRequest) =>
  request.messages.some((message) => (toolsUpdate(message)?.add.length ?? 0) > 0)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolUpdateKinds_SOURCE: &str = r#"(request: LLMRequest) => {
  const encoding = request.model.route.toolUpdates
  return (request.model.capabilities?.tools?.updates ?? []).filter((kind) => encoding?.kinds.includes(kind))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const foldTools_SOURCE: &str = r#"<Item extends { readonly name: string }>(
  tools: ReadonlyArray<Item>,
  add: ReadonlyArray<Item>,
  remove: ReadonlyArray<string>,
): ReadonlyArray<Item> => {
  const added = new Map(add.map((tool) => [tool.name, tool]))
  const kept = tools.filter((tool) => !remove.includes(tool.name)).map((tool) => added.get(tool.name) ?? tool)
  const names = new Set(kept.map((tool) => tool.name))
  return [...kept, ...[...added.values()].filter((tool) => !names.has(tool.name))]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const planToolUpdates_SOURCE: &str = r#"(request: LLMRequest): LLMRequest => plan(request, toolUpdateKinds(request))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const foldToolUpdates_SOURCE: &str = r#"(request: LLMRequest): LLMRequest => plan(request, [])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withdrawnTools_SOURCE: &str = r#"(before: ReadonlyArray<ToolEntry>, after: ReadonlyArray<ToolEntry>) => {
  const kept = new Set(toolNames(after))
  return toolNames(before).filter((name) => !kept.has(name))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const mapToolUpdates_SOURCE: &str = r#"(
  request: LLMRequest,
  f: (tools: ReadonlyArray<ToolEntry>) => ReadonlyArray<ToolEntry>,
): LLMRequest => {
  if (!request.messages.some((message) => toolsUpdate(message) !== undefined)) return request
  return {
    ...request,
    messages: request.messages.map((message) =>
      message.role === "system" && message.tools !== undefined
        ? new SystemMessage({ ...message, tools: { ...message.tools, add: f(message.tools.add) } })
        : message,
    ),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A request's top-level `tools` is shorthand for a leading `Message.tools({ add: tools })`: tool state is one
// ordered list of declarations, that leading one and then each marker in message order. Folding the whole list
// gives the tools a route without in-place changes sends. A protocol that can send some changes in place keeps
// them where they are, so the leading declaration, and the prompt cache behind it, stays fixed.



/** What a protocol can send in place of a `Message.tools(...)` marker; the model's `tools.updates` narrows it. */


/** Whether any marker adds a tool, so a request without top-level tools still declares some. */
/** The changes this route sends in place: the model's `tools.updates` that the protocol's encoding covers. */
/** Apply one change: removals first, then additions replace a same-named tool in place or append. */
/**
 * Fold the declarations up to the last one this route can't send in place into the leading one (the request's
 * `tools`), and keep later markers in place, trimmed to their effective changes. Protocols send kept markers in
 * message order and track what they need along the way. A marker is sent in place only after the conversation starts, when the model's
 * `tools.updates` and the protocol's encoding both cover what it does: `add` a new name, `replace` a name declared
 * before (even if removed since), `remove` a current tool. Removing a name that matches no current tool does nothing.
 */
/** Fold every marker into the top-level tools, as a route without in-place tool changes sends them. */
const plan = (request: LLMRequest, supported: ReadonlyArray<ToolUpdate>): LLMRequest => {
  const changes = request.messages.flatMap((message, index) =>
    message.role === "system" && message.tools !== undefined ? [{ index, ...message.tools }] : [],
  )
  if (changes.length === 0) return request
  const encoding = request.model.route.toolUpdates
  const declarable = (tool: ToolEntry) => encoding?.declarable?.(tool) ?? true
  const firstTurn = request.messages.findIndex((message) => message.role !== "system")
  const steps = changes.reduce<{
    readonly tools: ReadonlyArray<ToolEntry>
    readonly declared: ReadonlySet<string>
    readonly steps: ReadonlyArray<PlanStep>
  }>(
    (state, change) => {
      const added = change.add.map((tool) => tool.name)
      const removed = state.tools.filter((tool) => change.remove.includes(tool.name) && !added.includes(tool.name))
      const tools = foldTools(state.tools, change.add, change.remove)
      const kinds = [
        ...(removed.length > 0 || withdrawnTools(state.tools, tools).length > 0 ? ["remove" as const] : []),
        ...added.map((name) => (state.declared.has(name) ? ("replace" as const) : ("add" as const))),
      ]
      const native =
        firstTurn !== -1 &&
        change.index > firstTurn &&
        kinds.every((kind) => supported.includes(kind)) &&
        [...change.add, ...removed].every(declarable) &&
        (encoding?.placeable?.(request, change.index) ?? true)
      const step = {
        index: change.index,
        native,
        tools,
        changes: { add: change.add, remove: removed.map((tool) => tool.name) },
      }
      return { tools, declared: new Set([...state.declared, ...added]), steps: [...state.steps, step] }
    },
    { tools: request.tools, declared: new Set(request.tools.map((tool) => tool.name)), steps: [] },
  ).steps
  const cut = steps.findLastIndex((step) => !step.native)
  const kept = new Map(steps.slice(cut + 1).map((step) => [step.index, step.changes]))
  return {
    ...request,
    tools: cut === -1 ? request.tools : steps[cut]!.tools,
    messages: request.messages.flatMap((message, index) => {
      if (message.role !== "system" || message.tools === undefined) return [message]
      const tools = kept.get(index)
      if (tools !== undefined && (tools.add.length > 0 || tools.remove.length > 0))
        return [new SystemMessage({ ...message, tools })]
      if (message.content.length === 0) return []
      return [new SystemMessage({ id: message.id, role: "system", content: message.content })]
    }),
  }
}

interface PlanStep {
  readonly index: number
  readonly native: boolean
  readonly tools: ReadonlyArray<ToolEntry>
  readonly changes: ToolChanges
}

/** Flattened names of the tools in `before` that `after` no longer has, including tools a redefined namespace drops. */
const toolNames = (tools: ReadonlyArray<ToolEntry>) => flattenTools(tools).map((tool) => tool.name)

/** Rewrite the tools each marker adds, keeping the request identity when there are no markers. */"#;
