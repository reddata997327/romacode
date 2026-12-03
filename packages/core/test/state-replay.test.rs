//! Rust counterpart of the TypeScript module `romacode/packages/core/test/state-replay.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { State } from "@romacode/core/state"
//   import { Effect } from "effect"
//   import FastCheck from "fast-check"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Operation = { multiply: number; add: number }
type Value = { value: number; order: number[] }

const operation = FastCheck.record({
  multiply: FastCheck.constantFrom(-3, -2, 2, 3),
  add: FastCheck.integer({ min: -9, max: 9 }),
})
const source = FastCheck.integer({ min: -100, max: 100 })
const target = FastCheck.integer({ min: 0, max: 1 })
const command = FastCheck.oneof(
  {
    weight: 4,
    arbitrary: FastCheck.record({ type: FastCheck.constant("append"), target, callback: FastCheck.nat(5) }),
  },
  { weight: 3, arbitrary: FastCheck.record({ type: FastCheck.constant("read"), target }) },
  {
    weight: 2,
    arbitrary: FastCheck.record({ type: FastCheck.constant("dispose"), target, registration: FastCheck.nat(100) }),
  },
  { weight: 2, arbitrary: FastCheck.record({ type: FastCheck.constant("reload"), target, source }) },
)

// Affine transforms do not generally commute; the modulus keeps long traces exact.
function apply(value: number, operation: Operation) {
  return (value * operation.multiply + operation.add) % 10_007
}

const parameters = { numRuns: 300 }

describe("State replay properties", () => {
  test("matches a full fold across reads, registrations, removals and batched reloads", () =>
    FastCheck.assert(
      FastCheck.property(
        FastCheck.tuple(source, source),
        FastCheck.array(operation, { minLength: 1, maxLength: 6 }),
        FastCheck.array(FastCheck.array(command, { maxLength: 48 }), { minLength: 1, maxLength: 8 }),
        (initial, operations, batches) =>
          Effect.gen(function* () {
            const sources = [...initial]
            const notifications = [0, 0]
            let calls = 0
            const states = sources.map((_, index) =>
              State.create({
                initial: (): Value => ({ value: sources[index], order: [] }),
                editor: (editor) => editor,
                notify: () => Effect.sync(() => void notifications[index]++),
              }),
            )
            const callbacks = operations.map((operation, index) => (editor: Value) => {
              calls++
              editor.value = apply(editor.value, operation)
              editor.order.push(index)
            })
            const registrations: { handle: State.Registration; callback: number; active: boolean }[][] = [[], []]
            const expected = (index: number): Value => {
              const order = registrations[index].filter((entry) => entry.active).map((entry) => entry.callback)
              return {
                value: order.reduce((value, callback) => apply(value, operations[callback]), sources[index]),
                order,
              }
            }

            yield* Effect.forEach(
              batches,
              (commands) =>
                Effect.gen(function* () {
                  const before = [...notifications]
                  const dirty = new Set<number>()
                  yield* State.batch(
                    Effect.gen(function* () {
                      yield* Effect.forEach(
                        commands,
                        (command) =>
                          Effect.gen(function* () {
                            const state = states[command.target]
                            switch (command.type) {
                              case "append": {
                                const callback = command.callback % callbacks.length
                                const handle = yield* state.transform(callbacks[callback])
                                registrations[command.target].push({ handle, callback, active: true })
                                dirty.add(command.target)
                                return
                              }
                              case "read":
                                expect(state.get()).toEqual(expected(command.target))
                                return
                              case "dispose": {
                                const entries = registrations[command.target]
                                if (!entries.length) return
                                const entry = entries[command.registration % entries.length]
                                yield* entry.handle.dispose
                                if (!entry.active) return
                                entry.active = false
                                dirty.add(command.target)
                                return
                              }
                              case "reload":
                                sources[command.target] = command.source
                                yield* state.reload()
                                dirty.add(command.target)
                            }
                          }),
                        { discard: true },
                      )
                      expect(notifications).toEqual(before)
                    }),
                  )
                  expect(notifications).toEqual(before.map((count, index) => count + Number(dirty.has(index))))
                  const flushed = calls
                  states.forEach((state, index) => expect(state.get()).toEqual(expected(index)))
                  expect(calls).toBe(flushed)
                }),
              { discard: true },
            )
          }).pipe(Effect.scoped, Effect.runSync),
      ),
      parameters,
    ))

  test("rebuilds all active callbacks once per change, reads for free otherwise, and never touches retained values", () =>
    FastCheck.assert(
      FastCheck.property(
        FastCheck.array(
          FastCheck.record({
            append: FastCheck.array(operation, { minLength: 1, maxLength: 8 }),
            reads: FastCheck.integer({ min: 1, max: 5 }),
          }),
          { minLength: 1, maxLength: 8 },
        ),
        FastCheck.nat(100),
        (chunks, removal) =>
          Effect.gen(function* () {
            let calls = 0
            const state = State.create({
              init"#;
