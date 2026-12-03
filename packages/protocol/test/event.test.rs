//! Rust counterpart of the TypeScript module `romacode/packages/protocol/test/event.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { isRomacodeEvent, RomacodeEvent, type RomacodeEventEncoded } from "../src/groups/event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type JsonShape<Value> = Value extends string | number | boolean | null
  ? Value
  : Value extends undefined
    ? never
    : Value extends ReadonlyArray<infer Item>
      ? ReadonlyArray<JsonShape<Item>>
      : Value extends object
        ? {
            readonly [Key in keyof Value as undefined extends Value[Key] ? never : Key]: JsonShape<Value[Key]>
          } & {
            readonly [Key in keyof Value as undefined extends Value[Key] ? Key : never]?: JsonShape<
              Exclude<Value[Key], undefined>
            >
          }
        : Value

// JSON.stringify omits undefined object properties, so normalize them before
// requiring every runtime event shape to fit its encoded wire contract.
const wireReady: [JsonShape<RomacodeEvent>] extends [JsonShape<RomacodeEventEncoded>] ? true : false = true

test("classifies public events by type", () => {
  expect(isRomacodeEvent({ type: "server.connected" })).toBe(true)
  expect(isRomacodeEvent({ type: "mcp.status.changed" })).toBe(true)
  expect(isRomacodeEvent({ type: "mcp.resources.changed" })).toBe(true)
  expect(isRomacodeEvent({ type: "mcp.tools.changed" })).toBe(false)
  expect(isRomacodeEvent({ type: "acme.updated" })).toBe(false)
})

test("keeps public event runtime values within the encoded contract", () => {
  expect(wireReady).toBe(true)
})"#;
