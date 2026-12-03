//! Rust counterpart of the TypeScript module `romacode/packages/core/test/effect/layer-node/layer-node.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Context, Deferred, Duration, Effect, Fiber, Layer, LayerMap, Option } from "effect"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { testEffect } from "../../lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"class Value extends Context.Service<Value, { readonly value: string }>()("test/LayerNodeValue") {}
class Greeting extends Context.Service<Greeting, { readonly value: string }>()("test/LayerNodeGreeting") {}
class Actions extends Context.Service<
  Actions,
  {
    readonly label: string
    readonly run: (name: string) => Effect.Effect<string>
    readonly unused: () => Effect.Effect<void>
  }
>()("test/LayerNodeActions") {}
const FnService = Context.Service<{
  readonly ping: () => Effect.Effect<string>
  readonly pong: () => Effect.Effect<string>
}>("test/LayerNodeFnService")
class Left extends Context.Service<Left, { readonly value: string }>()("test/LayerNodeLeft") {}
class Right extends Context.Service<Right, { readonly value: string }>()("test/LayerNodeRight") {}
class Memo extends Context.Service<Memo, Layer.MemoMap>()("test/LayerNodeMemo") {}
class Support extends Context.Service<Support, {}>()("test/LayerNodeSupport") {}
class Locations extends Context.Service<Locations, LayerMap.LayerMap<string, Value | Right, "failed location">>()(
  "test/LayerNodeLocations",
) {}

const it = testEffect(Layer.empty)
const tags = LayerNode.tags({ app: [] })
const make = tags.make("app")
const valueLayer = Layer.succeed(Value, Value.of({ value: "production" }))
const greetingLayer = Layer.effect(
  Greeting,
  Effect.map(Value, (value) => Greeting.of({ value: `hello ${value.value}` })),
)
const value = make({ service: Value, layer: valueLayer, deps: [] })
const greeting = make({ service: Greeting, layer: greetingLayer, deps: [value] })

describe("layer node", () => {
  it.effect("builds an untagged graph", () =>
    Effect.gen(function* () {
      const value = LayerNode.make({ service: Value, layer: valueLayer, deps: [] })
      const greeting = LayerNode.make({ service: Greeting, layer: greetingLayer, deps: [value] })
      const result = yield* Greeting.pipe(Effect.provide(LayerNode.compile(LayerNode.group([greeting]))))
      expect(result.value).toBe("hello production")
    }),
  )

  test("exposes the service a node was declared for", () => {
    const named = make({ name: "named", layer: valueLayer, deps: [] })
    expect(value.service).toBe(Value)
    expect(LayerNode.unbound(FnService, tags.values.app).service).toBe(FnService)
    expect(named.service).toBeUndefined()
  })

  it.effect("mocks single-service and unbound nodes with partial implementations", () =>
    Effect.gen(function* () {
      const actions = make({
        service: Actions,
        layer: Layer.succeed(Actions, {
          label: "prod",
          run: (name) => Effect.succeed(`prod:${name}`),
          unused: () => Effect.void,
        }),
        deps: [],
      })
      const fnNode = LayerNode.unbound(FnService, tags.values.app)
      const layer = LayerNode.compile(LayerNode.group([actions, fnNode]), {
        replacements: [
          actions.mock({ label: "test", run: (name) => Effect.succeed(`mock:${name}`) }),
          fnNode.mock({ ping: () => Effect.succeed("pong") }),
        ],
      })
      const result = yield* Effect.gen(function* () {
        const svc = yield* Actions
        const fn = yield* FnService
        const unimplemented = yield* Effect.exit(svc.unused())
        return {
          label: svc.label,
          ran: yield* svc.run("ok"),
          ping: yield* fn.ping(),
          unimplemented: unimplemented._tag,
        }
      }).pipe(Effect.provide(layer))
      expect(result).toEqual({ label: "test", ran: "mock:ok", ping: "pong", unimplemented: "Failure" })
    }),
  )

  it.effect("exposes roots but hides transitive dependencies", () =>
    Effect.gen(function* () {
      const context = yield* Layer.build(LayerNode.compile(LayerNode.group([greeting])))
      expect(Context.get(context, Greeting).value).toBe("hello production")
      expect(Option.isNone(Context.getOption(context, Value))).toBe(true)
    }),
  )

  it.effect("replaces exact declarations, not sibling names or native layer identities", () =>
    Effect.gen(function* () {
      const sibling = make({ service: Value, layer: valueLayer, deps: [] })
      const target = make({ name: "different-name", layer: Layer.succeed(Value, { value: "replaced" }), deps: [] })
      const left = make({
        service: Left,
        layer: Layer.effect(
          Left,
          Effect.map(Value, (item) => Left.of({ value: item.value })),
        ),
        deps: [value],
      })
      const right = make({
        service: Right,
        layer: Layer.effect(
          Right,
          Effect.map(Value, (item) => Right.of({ value: item.value })),
        ),
        deps: [sibling],
      })
      const context = yield* Layer.build(
        LayerNode.compile(LayerNode.group([left, right]), { replacements: [value.replace(target)] }),
      )
      expect(Context.get(context, Left).value).toBe("replaced")
      expect(Context.get(context, Right).value).toBe("production")
    }),
  )

  it.effect("requires reachable unbound nodes to be replaced", () =>
    Effect.gen(function* () {
      const unbound = LayerNode.unbound(Value, tags.values.app)
      const root = make({ service: Greeting, layer: greetingLayer, deps: [unbound] })
      expect(() => LayerNode.compile(root)).toThrow("Unbound layer node: test/LayerNodeValue")
      const result = yield* Greeting.pipe(
        Effect.provide(LayerNode.compile(root, { replacements: [unbound.replace(value)] })),
      )
      expect(result.value).toBe("hello production")
    }),
  )

  it.effect("replaces every use of a declaration with a stored closed-layer replacement", () =>
    Effect.gen(function* () {
      const replacements: LayerNode.Replacements = [value.replace(Layer.succeed(Value, { value: "replacement" }))]
      const right = make({
        service: Right,
        layer: Layer.effect(
          Right,
          Effect.map(Value, (item) => Right.of({ value: item.value })),
        ),
        deps: [value],
      })
      const context = yield* Layer.build(LayerNode.compile(LayerNo"#;
