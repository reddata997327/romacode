//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/sync/record.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Checkpoint = String /* typeof Checkpoint.Type */; // original: type Checkpoint = typeof Checkpoint.Type
pub type Record = String /* typeof Record.Type */; // original: type Record = typeof Record.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Storage {
    pub get: String /* (key: string) => Effect.Effect<unknown> */,
    pub set: String /* (key: string, value: Record) => Effect.Effect<void> */,
    pub remove: String /* (key: string) => Effect.Effect<void> */,
    pub scan: String /* (options: { readonly prefix: string }) => Effect.Effect<{ */,
    pub entries: Vec<String /* readonly { readonly key: string } */>,
}
pub fn make(_storage: Storage) {
    // return {
    //     get: Effect.fn("SessionRecord.get")(function* (sessionID: string, configDir?: string) {
    //       const saved = Schema.decodeUnknownOption(Record)(yield* storage.get(key(sessionID, configDir)))
    //       return Option.getOrUndefined(saved)
    //     }),
    //     set: (sessionID: string, record: Record, configDir?: string) => storage.set(key(sessionID, configDir), record),
    //     remove: Effect.fn("SessionRecord.remove")(function* (sessionID: string) {
    //       yield* storage.remove(key(sessionID))
    //       const folders = yield* storage.scan({ prefix: `${key(sessionID)}:` })
    //       for (const entry of folders.entries) yield* storage.remove(entry.key)
    //     }),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Checkpoint = Schema.Struct({ hash: Schema.String, claudeMessageID: Schema.optional(Schema.String) })
const Record = Schema.Struct({
  claudeSessionID: Schema.String,
  history: Schema.optional(Schema.Array(Checkpoint)),
  // After cancellation, Claude owns the partial reply; history ends at the input it received.
  interrupted: Schema.optional(Schema.Boolean),
})




// Each Claude config folder has its own transcripts, so a chat keeps one record per folder.
function key(sessionID: string, configDir?: string) {
  return configDir ? `sessions/${sessionID}:${configDir}` : `sessions/${sessionID}`
}"#;
