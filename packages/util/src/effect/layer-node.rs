//! Rust counterpart of the TypeScript module `romacode/packages/util/src/effect/layer-node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Brand, Context, Effect, Layer, Scope } from "effect"
//   import { Teardown } from "../teardown.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Tag = String /* string> = Name & Brand.Brand<"LayerNode.Tag"> */; // original: type Tag = string> = Name & Brand.Brand<"LayerNode.Tag">
pub type Graph = String /* never, T extends Tag | undefined = Tag | undefined> = GraphValue<A, E, T> */; // original: type Graph = never, T extends Tag | undefined = Tag | undefined> = GraphValue<A, E, T>
pub type Node = String /* never, T extends Tag | undefined = undefined, HasService extends boolean = true> = NodeValue<
  A,
  E,
  T,
  HasService
> */; // original: type Node = never, T extends Tag | undefined = undefined, HasService extends boolean = true> = NodeValue<
  A,
  E,
  T,
  HasService
>
pub type Provider = String /* never,
  T extends Tag | undefined = undefined,
  HasService extends boolean = true,
> = ProviderNode<A, E, T, HasService> */; // original: type Provider = never,
  T extends Tag | undefined = undefined,
  HasService extends boolean = true,
> = ProviderNode<A, E, T, HasService>
pub type Replacement = ReplacementValue; // original: type Replacement = ReplacementValue
pub type Replacements = Vec<String /* readonly Replacement */>; // original: type Replacements = readonly Replacement[]
pub type Output = String /* CommonOutput<Item, Item extends Graph<infer A, unknown> ? A : never> */; // original: type Output = CommonOutput<Item, Item extends Graph<infer A, unknown> ? A : never>
pub type TagConfig = String /* Readonly<Record<string, readonly string[]>> */; // original: type TagConfig = Readonly<Record<string, readonly string[]>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tags {
    pub values: String /* { readonly [Name in TagNames<Config>]: Tag<Name> } */,
    pub make: String /* <Name extends TagNames<Config>>(name: Name) => TagMaker<Config, Name> */,
}
pub type TagMaker = String /* <
  const Implementation extends Layer.Any,
  const Items extends GraphList,
  const Service extends Context.Service.Any = never,
>(
  input: BaseInput<Implementation, Items, Service> & CheckTags<Items, Name | Config[Name][number]>,
) => Provider<
  LayerOutput<Implementation>,
  Layer.Error<Implementation> | GraphError<Items[number]>,
  Tag<Name>,
  HasServiceKey<Service>
> */; // original: type TagMaker = <
  const Implementation extends Layer.Any,
  const Items extends GraphList,
  const Service extends Context.Service.Any = never,
>(
  input: BaseInput<Implementation, Items, Service> & CheckTags<Items, Name | Config[Name][number]>,
) => Provider<
  LayerOutput<Implementation>,
  Layer.Error<Implementation> | GraphError<Items[number]>,
  Tag<Name>,
  HasServiceKey<Service>
>
// Original TypeScript signature (returns Tags<Config>).
pub fn tags(_keyof_Config___string: String) {
    // const values = Object.fromEntries(Object.keys(config).map((name) => [name, makeTag(name)])) as Tags<Config>["values"]
    //   return {
    //     values,
    //     make: <Name extends TagNames<Config>>(name: Name): TagMaker<Config, Name> =>
    //       ((input) => makeProvider(input, values[name])) as TagMaker<Config, Name>,
    //   }
}
// Original TypeScript signature (returns Provider<
  LayerOutput<Implementation>,
  Layer.Error<Implementation> | GraphError<Items[number]>,
  T,
  HasServiceKey<Service>
>).
pub fn make(_input: String /* BaseInput<Implementation */, _Items: String, _Service____TagInput_T_: String) {
    // return makeProvider<Implementation, Items, T, HasServiceKey<Service>>(input, input.tag as T)
}
// Original TypeScript signature (returns Node<R, never, T>).
pub fn unbound(_service: String /* Context.Key<R */, _Shape__________IsSingle_NoInfer_R____extends__true____unknown_____readonly__Service_must_be_a_single_service_key___NoInfer_R____: String, _tag: T) {
    // return new NodeValue({ kind: "unbound", name: service.key, service }, tag)
}
// Original TypeScript signature (returns Graph<ListOutput<Items>, GraphError<Items[number]>, GraphTag<Items[number]>>).
pub fn group(_dependencies: Items) {
    // return new GraphValue({ kind: "group", name: "group", dependencies: [...dependencies] })
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompileOptions {
    pub replacements: Option<Replacements>,
    pub shared: Option<Tag>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Host {
    pub tag: T,
    pub context: String /* Context.Context<never> */,
    pub replacements: Option<Replacements>,
    pub host: Host,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChildOptions {
    pub host: Host,
    pub replacements: Option<Replacements>,
}
pub fn tagged(_root: String /* Graph<never */, _unknown_: String, _tag: Tag, _replacements: Vec<String /* Replacements = */>) {
    // const targets = replacementTargets(replacements)
    //   const seen = new Set<AnyGraph>()
    //   const found: Graph<never, unknown>[] = []
    //   const visit = (graph: AnyGraph): void => {
    //     if (seen.has(graph)) return
    //     seen.add(graph)
    //     const replacement = targets.get(graph)
    //     if (replacement && replacement !== graph) return visit(replacement)
    //     if (graph instanceof NodeValue && graph.tag === tag) found.push(graph)
    //     const definition = graph[GraphTypeId]
    //     if (definition.kind !== "unbound") definition.dependencies.forEach(visit)
    //   }
    //   visit(root)
    //   return found
}
// Original TypeScript signature (returns Layer.Layer<A, E>).
pub fn compile(_root: String /* Graph<A */, _E_: String, _options: String /* CompileOptions = {} */) {
    // return compileGraph(root, options.replacements ?? [], options.shared)
}
// Original TypeScript signature (returns Layer.Layer<A, E>).
pub fn compileChild(_root: String /* Graph<A */, _E_: String, _options: ChildOptions) {
    // const own = options.replacements ?? []
    //   const rejected = own.find((item) => item[ReplacementTypeId].source.tag === options.host.tag)
    //   if (rejected) {
    //     throw new Error(
    //       `Cannot replace ${rejected[ReplacementTypeId].source.name} in a child graph: its host builds ${options.host.tag} nodes`,
    //     )
    //   }
    //   return compileGraph(root, [...(options.host.replacements ?? []), ...own], undefined, options.host)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const GraphTypeId = Symbol("LayerNode.Graph")
const VarianceTypeId = Symbol("LayerNode.Variance")
const NodeTypeId = Symbol("LayerNode.Node")
const ReplacementTypeId = Symbol("LayerNode.Replacement")

const makeTag = Brand.nominal<Tag>()

type AnyGraph = Graph<never, unknown>
type AnyNode = AnyGraph & { readonly [NodeTypeId]: unknown; readonly tag: Tag | undefined }
type RuntimeLayer = Layer.Layer<never, unknown, unknown>
type GraphList = readonly [] | readonly [AnyGraph, ...AnyGraph[]]

type GraphError<Item> = Item extends Graph<never, infer E> ? E : never
type GraphTag<Item> = Item extends Graph<never, unknown, infer T> ? T : never
type CommonOutput<Item, A> = A extends unknown ? ([Item] extends [Graph<A, unknown>] ? A : never) : never
type LayerOutput<Item extends Layer.Any, A = Layer.Success<Item>> = A extends unknown
  ? [Item] extends [Layer.Layer<A, unknown, unknown>]
    ? A
    : never
  : never
type ListOutput<Items extends readonly AnyGraph[], A = never> = [Items] extends [
  readonly [infer Head extends AnyGraph, ...infer Tail extends readonly AnyGraph[]],
]
  ? ListOutput<Tail, A | Output<Head>>
  : A
type IsSingle<T, All = T> = 0 extends 1 & T
  ? false
  : [T] extends [never]
    ? false
    : T extends unknown
      ? [All] extends [T]
        ? true
        : false
      : false
type MockShape<A> = [IsSingle<A>] extends [true]
  ? [A] extends [Context.ServiceClass.Shape<string, infer S>]
    ? [S] extends [object]
      ? S
      : never
    : [A] extends [object]
      ? A
      : never
  : never
type HasServiceKey<Service> = [Service] extends [never] ? false : true

type Definition =
  | {
      readonly kind: "group"
      readonly name: string
      readonly dependencies: readonly AnyGraph[]
      readonly service?: undefined
    }
  | { readonly kind: "unbound"; readonly name: string; readonly service: Context.Service.Any }
  | {
      readonly kind: "layer"
      readonly name: string
      readonly implementation: RuntimeLayer
      readonly dependencies: readonly AnyGraph[]
      readonly service?: Context.Service.Any
    }

class GraphValue<in A, out E, out T extends Tag | undefined> {
  declare private readonly graph: void
  // Public symbol types survive declaration emit; the private brand prevents structural forgery.
  declare readonly [VarianceTypeId]: {
    readonly output: (_: A) => void
    readonly error: () => E
    readonly tags: () => T
  }

  readonly [GraphTypeId]: Definition

  constructor(definition: Definition) {
    this[GraphTypeId] = definition
  }

  get name() {
    return this[GraphTypeId].name
  }
}

class NodeValue<
  in out A,
  in out E,
  in out T extends Tag | undefined,
  HasService extends boolean = true,
> extends GraphValue<A, E, T> {
  // Forgetting part of a node's contract must not authorize a weaker replacement.
  declare readonly [NodeTypeId]: (_: [A, E, T]) => [A, E, T]
  declare private readonly hasService: HasService

  constructor(
    definition: Exclude<Definition, { kind: "group" }>,
    readonly tag: T,
  ) {
    super(definition)
  }

  /** The service this node was declared for. Only nodes declared with a `service` have one. */
  get service(): HasService extends true ? Context.Key<A, unknown> : undefined {
    return this[GraphTypeId].service as HasService extends true ? Context.Key<A, unknown> : undefined
  }

  /** Replace this declaration, including every dependency on it, without acquiring its old wiring. */
  replace<const Target extends AnyNode | Layer.Any>(
    this: Node<A, E, T, boolean>,
    replacement: Target & CheckReplacement<A, E, T, Target>,
  ): Replacement {
    if (replacement instanceof NodeValue) {
      if (replacement.tag !== this.tag) throw new Error(`Cannot replace ${this.name} across tags`)
      return new ReplacementValue(this, replacement)
    }
    if (!Layer.isLayer(replacement)) throw new Error("A replacement must be a node or an Effect Layer")
    return new ReplacementValue(this, makeProvider({ name: this.name, layer: replacement, deps: [] }, this.tag))
  }

  /** Replace this single-service declaration with a partial mock backed by `Layer.mock`. */
  mock(
    this: [HasService] extends [true] ? ([MockShape<A>] extends [never] ? never : Node<A, E, T, true>) : never,
    implementation: Layer.PartialEffectful<MockShape<A>>,
  ): Replacement {
    const service = this.service
    if (!service) throw new Error(`Cannot mock layer node without a service: ${this.name}`)
    return new ReplacementValue(
      this,
      makeProvider(
        {
          service,
          layer: Layer.mock(service as Context.Key<A, MockShape<A>>, implementation),
          deps: [],
        },
        this.tag,
      ),
    )
  }
}

class ProviderNode<
  in out A,
  in out E,
  in out T extends Tag | undefined,
  HasService extends boolean = true,
> extends NodeValue<A, E, T, HasService> {
  /** Decorate the implementation while preserving its dependency wiring and service contract. */
  mapLayer(
    this: Provider<A, E, T, HasService>,
    f: <R>(layer: Layer.Layer<A, E, R>) => Layer.Layer<A, E, R>,
  ): Provider<A, E, T, HasService> {
    const definition = this[GraphTypeId]
    if (definition.kind !== "layer") throw new Error(`Cannot map unbound layer node: ${this.name}`)
    return new ProviderNode(
      { ...definition, implementation: f(definition.implementation as Layer.Layer<A, E, unknown>) },
      this.tag,
    )
  }
}

class ReplacementValue {
  declare private readonly checked: void
  readonly [ReplacementTypeId]: { readonly source: AnyNode; readonly target: AnyNode }

  constructor(source: AnyNode, target: AnyNode) {
    this[ReplacementTypeId] = { source, target }
  }
}

type CheckErrors<Expected, Actual> = [Exclude<Actual, Expected>] extends [never]
  ? never
  : { readonly "New replacement errors": Exclude<Actual, Expected> }

type CheckReplacement<A, E, T, Target> = [ReplacementErrors<A, E, T, Target>] extends [never]
  ? unknown
  : ReplacementErrors<A, E, T, Target>

type Replacemen"#;
