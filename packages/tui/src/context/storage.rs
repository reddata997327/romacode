//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/storage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { batch, createContext, onCleanup, useContext, type ParentProps } from "solid-js"
//   import { createStore, produce, reconcile, type Store } from "solid-js/store"
//   import path from "path"
//   import { mkdirSync, readFileSync } from "fs"
//   import { Flock } from "@romacode/util/flock"
//   import { writeJsonAtomic } from "../util/persistence"
//   import { safeWatch } from "../util/watch"
//   import { useTuiApp, useTuiPaths } from "./runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Storage {
    pub key: String /* string, */,
    pub options: String /* Options<Value>, */,
}
pub fn createStorage(_root: String, _channel: String) {
    // const entries = new Map<string, { readonly value: Entry<object>; readonly reload: () => void }>()
    //   const memories = new Map<string, MemoryEntry<object>>()
    //   const pending = new Set<Promise<void>>()
    //   const directory = path.join(root, segment(channel), "tui")
    //   const locks = path.join(root, segment(channel), "locks")
    //   mkdirSync(directory, { recursive: true })
    //
    //   const storage: Storage = {
    //     store<Value extends object>(key: string, options: Options<Value>) {
    //       const file = path.join(directory, segment(key) + ".json")
    //       const existing = entries.get(file)
    //       if (existing) return existing.value as Entry<Value>
    //
    //       const load = () => {
    //         try {
    //           return clone(JSON.parse(readFileSync(file, "utf8")) as Value)
    //         } catch {
    //           return clone(options.initial)
    //         }
    //       }
    //       const [store, setStore] = createStore(load())
    //       const merge = (next: Value) => reconcile(next, { key: options.key })
    //       const reload = () => batch(() => setStore(merge(load())))
    //       const update = (mutation: (draft: Value) => void) => {
    //         const operation = Flock.withLock(
    //           file,
    //           async () => {
    //             const draft = load()
    //             mutation(draft)
    //             const next = clone(draft)
    //             await writeJsonAtomic(file, next)
    //             batch(() => setStore(merge(next)))
    //           },
    //           { dir: locks },
    //         )
    //         pending.add(operation)
    //         operation.then(
    //           () => pending.delete(operation),
    //           () => pending.delete(operation),
    //         )
    //         return operation
    //       }
    //       const entry = [store, update] as const
    //       entries.set(file, { value: entry as Entry<object>, reload })
    //       return entry
    //     },
    //     memory<Value extends object>(key: string, options: { readonly initial: Value }) {
    //       const existing = memories.get(key)
    //       if (existing) return existing as MemoryEntry<Value>
    //       const [store, setStore] = createStore(options.initial)
    //       const entry = [store, (mutation: (draft: Value) => void) => setStore(produce(mutation))] as const
    //       memories.set(key, entry as MemoryEntry<object>)
    //       return entry
    //     },
    //     async flush() {
    //       const failures: unknown[] = []
    //       while (pending.size > 0) {
    //         const results = await Promise.allSettled(pending)
    //         failures.push(...results.filter((result) => result.status === "rejected").map((result) => result.reason))
    //       }
    // // ... (truncated 23 lines)
}
pub fn StorageProvider(_props: ParentProps) {
    // const result = createStorage(useTuiPaths().state, useTuiApp().channel)
    //   onCleanup(result.close)
    //   return <Context.Provider value={result.storage}>{props.children}</Context.Provider>
}
pub fn useStorage() {
    // const storage = useContext(Context)
    //   if (!storage) throw new Error("StorageProvider is missing")
    //   return storage
}
pub fn useStorageOptional() {
    // return useContext(Context)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Options<Value extends object> = {
  readonly initial: Value
  /** Reconcile key for arrays inside the stored value, preserving item identity across updates. Defaults to "id". */
  readonly key?: string
}

type Entry<Value extends object> = readonly [Store<Value>, (mutation: (draft: Value) => void) => Promise<void>]
type MemoryEntry<Value extends object> = readonly [Store<Value>, (mutation: (draft: Value) => void) => void]



function clone<Value extends object>(value: Value) {
  const json = JSON.stringify(value)
  if (json === undefined) throw new TypeError("Storage values must be JSON-compatible objects")
  const result = JSON.parse(json) as Value
  if (typeof result !== "object" || result === null) throw new TypeError("Storage values must be objects")
  return result as Value
}

function segment(value: string) {
  if (!/^[a-zA-Z0-9][a-zA-Z0-9._-]*$/.test(value) || value === "." || value === "..")
    throw new TypeError(`Invalid storage segment: ${value}`)
  return value
}



const Context = createContext<Storage>()"#;
