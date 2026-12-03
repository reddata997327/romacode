//! Rust counterpart of the TypeScript module `romacode/packages/core/src/instruction-discovery.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer, Schema, Types } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { createPatch } from "diff"
//   import { Bus } from "./bus.js"
//   import { Instructions } from "./instructions/index.js"
//   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct File {
}

impl File {
}
pub const Event_SOURCE: &str = r#"{
  Updated: Bus.ephemeral({ type: "instruction-discovery.updated", schema: {} }),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Data {
    pub files: String /* Map<string, Types.DeepMutable<File>> */,
    pub available: bool,
}
pub type Editor = String /* {
  list: () => readonly Types.DeepMutable<File>[]
  // Map insertion order is render order: config adds global then nearest-to-farthest project files */; // original: type Editor = {
  list: () => readonly Types.DeepMutable<File>[]
  // Map insertion order is render order: config adds global then nearest-to-farthest project files
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub project: bool,
    pub global: bool,
    pub claude: bool,
    pub list: String /* () => Effect.Effect<File[] | Instructions.Unavailable> */,
    pub load: String /* () => Effect.Effect<Instructions.List> */,
}
pub const Options_SOURCE: &str = r#"Schema.Struct({
  project: Schema.optional(Schema.Boolean),
  global: Schema.optional(Schema.Boolean),
  claude: Schema.optional(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* typeof Options.Type */; // original: type Options = typeof Options.Type
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layer_SOURCE: &str = r#"(options?: Options) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const bus = yield* Bus.Service
      const state = State.create<Data, Editor>({
        name: "instruction-discovery",
        initial: () => ({ files: new Map(), available: true }),
        editor: (editor) => ({
          list: () => Array.from(editor.files.values()),
          add: (file) => editor.files.set(file.path, new File(file) as Types.DeepMutable<File>),
          update: (path, update) => {
            const current = editor.files.get(path)
            if (!current) return
            update(current)
            current.path = path
          },
          remove: (path) => editor.files.delete(path),
          unavailable: () => {
            editor.available = false
          },
        }),
        notify: () => bus.publish(Event.Updated, {}).pipe(Effect.asVoid),
      })

      const source = (value: ReadonlyArray<File> | Instructions.Unavailable | Instructions.Removed) =>
        Instructions.make<ReadonlyArray<File>>({
          key,
          codec: Schema.toCodecJson(Files),
          read: Effect.succeed(value),
          render: {
            initial: render,
            changed: renderUpdate,
            removed: () => "Previously loaded instructions no longer apply.",
          },
        })

      const list = Effect.fn("InstructionDiscovery.list")(function* () {
        const current = state.get()
        if (!current.available) return Instructions.unavailable
        ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn configured(_options: Options) {
    // return makeLocationNode({
    //     service: Service,
    //     layer: layer(options),
    //     deps: [Bus.node],
    //   })
}
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn filenames(_discovery: String /* Pick<Interface */, __claude__: String) {
    // return discovery.claude ? ["AGENTS.md", "CLAUDE.md"] : ["AGENTS.md"]
}
pub fn render(_files: String /* ReadonlyArray<File> */) {
    // return files.map((file) => `Instructions from: ${file.path}\n${file.content}`).join("\n\n")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

const Files = Schema.Array(File)
const key = Instructions.Key.make("core/instructions")


  // sibling contributors interleave by transform registration order.
  add: (file: File) => void
  update: (path: string, update: (file: Types.DeepMutable<File>) => void) => void
  remove: (path: string) => void
  unavailable: () => void
}







// CLAUDE.md stands in for AGENTS.md in a directory that has none.




function renderUpdate(previous: ReadonlyArray<File>, current: ReadonlyArray<File>) {
  const changes = Instructions.diffByKey(
    previous,
    current,
    (file) => file.path,
    (before, after) => before.content !== after.content,
  )
  const parts = [
    ...changes.removed.map((file) => `The instructions from ${file.path} no longer apply.`),
    ...changes.added.map((file) => `New instructions apply from:\n${render([file])}`),
    ...changes.changed.map(({ previous: before, current: after }) => {
      const patch = createPatch(after.path, before.content, after.content, "", "", { context: 3 })
      const diff = [
        `The instructions from ${after.path} changed. Here's the diff:`,
        "```diff",
        patch.slice(patch.indexOf("@@")).trimEnd(),
        "```",
      ].join("\n")
      const replacement = `The instructions changed:\n${render([after])}`
      return diff.length < replacement.length ? diff : replacement
    }),
  ]
  return parts.length === 0 ? undefined : parts.join("\n\n")
}"#;
