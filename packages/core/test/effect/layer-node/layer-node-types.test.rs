//! Rust counterpart of the TypeScript module `romacode/packages/core/test/effect/layer-node/layer-node-types.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { test } from "bun:test"
//   import { Context, Effect, Layer } from "effect"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode, makeLocationNode } from "@romacode/util/effect/app-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"class A extends Context.Service<
  A,
  { readonly read: () => Effect.Effect<string>; readonly write: () => Effect.Effect<void> }
>()("test/LayerNodeA") {}
class B extends Context.Service<B, {}>()("test/LayerNodeB") {}
class C extends Context.Service<C, {}>()("test/LayerNodeC") {}
class LayerError {
  readonly _tag = "LayerError"
}
class OtherError {
  readonly _tag = "OtherError"
}

// Keep intentionally invalid expressions out of runtime execution.
const contracts = (tag: LayerNode.Tag<"app"> | LayerNode.Tag<"other">, flag: boolean) => {
  const tags = LayerNode.tags({ app: [] })
  const make = tags.make("app")
  const aLayer = Layer.succeed(A, A.of({ read: () => Effect.succeed("a"), write: () => Effect.void }))
  const bLayer = Layer.effect(B, Effect.as(A, B.of({})))
  const cLayer = Layer.effect(
    C,
    Effect.gen(function* () {
      yield* A
      yield* B
      return C.of({})
    }),
  )
  const a = make({ service: A, layer: aLayer, deps: [] })
  const b = make({ service: B, layer: bLayer, deps: [a] })
  const c = make({ service: C, layer: cLayer, deps: [a, b] })
  const ab = make({ name: "a-and-b", layer: Layer.mergeAll(aLayer, Layer.succeed(B, {})), deps: [] })
  const failing = make({ service: A, layer: Layer.effect(A, Effect.fail(new LayerError())), deps: [] })
  const dependent = make({ service: B, layer: bLayer, deps: [failing] })
  const inputA = LayerNode.unbound(A, tags.values.app)
  const group = LayerNode.group([a, b])

  make({ name: "manual-a", layer: aLayer, deps: [] })
  // @ts-expect-error A node must have a service or name
  make({ layer: aLayer, deps: [] })
  // @ts-expect-error Service and name are mutually exclusive
  make({ service: A, name: "a", layer: aLayer, deps: [] })
  // @ts-expect-error An explicit tagged contract requires a corresponding runtime tag
  LayerNode.make<typeof aLayer, readonly [], typeof tags.values.app>({ service: A, layer: aLayer, deps: [] })
  // @ts-expect-error B requires A
  make({ service: B, layer: bLayer, deps: [] })
  // @ts-expect-error C requires A and B
  make({ service: C, layer: cLayer, deps: [a] })
  const erasedLayer: Layer.Any = bLayer
  // @ts-expect-error Erasing a Layer's contract cannot hide its inputs and errors
  make({ service: B, layer: erasedLayer, deps: [] })

  LayerNode.compile(c) satisfies Layer.Layer<C, never, never>
  LayerNode.compile(dependent) satisfies Layer.Layer<B, LayerError, never>
  LayerNode.compile(group) satisfies Layer.Layer<A | B, never, never>
  LayerNode.compile(LayerNode.group([])) satisfies Layer.Layer<never>
  // @ts-expect-error An empty graph cannot supply arbitrary services
  LayerNode.compile(LayerNode.group([])) satisfies Layer.Layer<A>
  LayerNode.compile(inputA, { replacements: [inputA.replace(a)] }) satisfies Layer.Layer<A, never, never>
  // @ts-expect-error A is a private dependency, not a root output
  LayerNode.compile(c) satisfies Layer.Layer<A | C>
  // @ts-expect-error Dependency failures are not erased
  LayerNode.compile(dependent) satisfies Layer.Layer<B>

  const replacements: LayerNode.Replacements = [a.replace(aLayer), a.replace(ab), failing.replace(a)]
  const replacement: LayerNode.Replacement = a.replace(Layer.mergeAll(aLayer, Layer.succeed(B, {})))
  LayerNode.compile(a, { replacements: [...replacements, replacement] })
  inputA.replace(a)
  a.replace(a)
  // @ts-expect-error Closed layer replacements must provide every source output
  ab.replace(aLayer)
  // @ts-expect-error Node replacements must provide every source output
  ab.replace(a)
  // @ts-expect-error Replacement must provide A
  a.replace(Layer.succeed(B, {}))
  // @ts-expect-error Node replacement must provide A
  a.replace(b)
  // @ts-expect-error Raw layers with inputs are not closed
  a.replace(Layer.effect(A, Effect.as(B, A.of({}))))
  // @ts-expect-error Replacement cannot introduce a new error
  a.replace(Layer.effect(A, Effect.fail(new OtherError())))
  // @ts-expect-error Node replacement cannot introduce a new error
  a.replace(failing)
  // @ts-expect-error Existing errors do not authorize unrelated replacement errors
  failing.replace(Layer.effect(A, Effect.fail(new OtherError())))
  // @ts-expect-error Every alternative of a node replacement must supply A
  a.replace(flag ? a : b)
  // @ts-expect-error Every alternative of a raw-layer replacement must supply A
  a.replace(flag ? aLayer : Layer.succeed(B, {}))
  // @ts-expect-error A valid alternative cannot hide a new error in another alternative
  a.replace(flag ? a : failing)
  a.replace(flag ? a : ab)
  failing.replace(flag ? a : failing)
  // @ts-expect-error Storing replacements must not erase their validation
  const invalidStored: LayerNode.Replacements = [a.replace(b)]
  // @ts-expect-error Raw tuples cannot be stored as opaque replacements
  const rawStored: LayerNode.Replacements = [[a, aLayer]]
  // @ts-expect-error Raw tuples cannot be supplied to compile
  LayerNode.compile(a, { replacements: [[a, aLayer]] })
  // @ts-expect-error Replacements are not structurally forgeable
  const forged: LayerNode.Replacement = { source: a, target: a }
  const mockedA: LayerNode.Replacement = a.mock({ read: () => Effect.succeed("mock") })
  const mockedUnbound: LayerNode.Replacement = inputA.mock({ read: () => Effect.succeed("mock") })
  LayerNode.compile(a, { replacements: [mockedA, mockedUnbound] })
  // @ts-expect-error Mock implementation must match the service shape
  a.mock({ read: () => Effect.succeed(123) })
  // @ts-expect-error Multi-service nodes cannot be mocked as a single service
  ab.mock({})
  const detachedMock = a.mock
  // @ts-expect-error Mock authority requires its checked receiver
  detachedMock({})
  const namedA = make({ name: "named-a", layer: aLayer, deps: [] })
  namedA.replace(aLayer)
  a.replace(namedA)
  a.mapLayer((layer) => layer).mock({ read: () => Effect.succeed("mock") })
  // @ts-expect-error Named nodes without an explicit service key cannot be mocked
  namedA.mock({ read: () => Effect.succeed("moc"#;
