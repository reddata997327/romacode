//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/rpc.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { StandardSchemaV1 } from "@standard-schema/spec"
//   import type { JsonSchema, Schema } from "effect"
//   import type { Event } from "./event.js"
//   import type { Location } from "./location.js"
//   import type { Tool } from "./tool.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ErrorMap = String /* Readonly<Record<string, Tool.ValueSchema>> & {
  readonly [Name in `rpc.${string}`]?: never
} */; // original: type ErrorMap = Readonly<Record<string, Tool.ValueSchema>> & {
  readonly [Name in `rpc.${string}`]?: never
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Method {
    pub input: String /* Tool.ValueSchema */,
    pub output: String /* Tool.ValueSchema */,
    pub errors: Option<ErrorMap>,
}
pub type PortableValueSchema = String /* StandardSchemaV1<unknown, unknown> | JsonSchema.JsonSchema */; // original: type PortableValueSchema = StandardSchemaV1<unknown, unknown> | JsonSchema.JsonSchema
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PortableMethod {
    pub input: PortableValueSchema,
    pub output: PortableValueSchema,
    pub errors: Option<String /* Readonly<Record<string, PortableValueSchema>> & { */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventDefinition {
    pub schema: EventValueSchema,
}
pub type PortableEventDefinition = String /* EventDefinition & { readonly schema: PortableEventValueSchema } */; // original: type PortableEventDefinition = EventDefinition & { readonly schema: PortableEventValueSchema }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Definition {
    pub id: String,
    pub methods: String /* Readonly<Record<string, Method>> & { readonly events?: never } */,
    pub events: String /* Readonly<Record<string, EventDefinition>> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PortableDefinition {
    pub methods: String /* Readonly<Record<string, PortableMethod>> & { readonly events?: never } */,
    pub events: String /* Readonly<Record<string, PortableEventDefinition>> */,
}
pub fn define(_definition: D) {
    // const reserved = Object.values(definition.methods)
    //     .flatMap((method) => Object.keys(method.errors ?? {}))
    //     .find((name) => name.startsWith("rpc."))
    //   if (reserved) throw new Error(`RPC error names starting with "rpc." are reserved: ${reserved}`)
    //   return definition
}
pub type Input = String /* S extends Schema.Top
  ? S["Encoded"]
  : S extends StandardSchemaV1
    ? StandardSchemaV1.InferInput<S>
    : unknown */; // original: type Input = S extends Schema.Top
  ? S["Encoded"]
  : S extends StandardSchemaV1
    ? StandardSchemaV1.InferInput<S>
    : unknown
pub type Output = String /* S extends Schema.Top
  ? S["Type"]
  : S extends StandardSchemaV1
    ? StandardSchemaV1.InferOutput<S>
    : unknown */; // original: type Output = S extends Schema.Top
  ? S["Type"]
  : S extends StandardSchemaV1
    ? StandardSchemaV1.InferOutput<S>
    : unknown
pub type HandlerOutput = String /* S extends Schema.Top ? Output<S> : Input<S> */; // original: type HandlerOutput = S extends Schema.Top ? Output<S> : Input<S>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Failure {
    pub type: Type,
    pub message: String,
    pub data: Option<Data>,
}
pub type SystemError = String /* Failure<
  | "rpc.unavailable"
  | "rpc.method_not_found"
  | "rpc.invalid_input"
  | "rpc.invalid_output"
  | "rpc.internal",
  never
> */; // original: type SystemError = Failure<
  | "rpc.unavailable"
  | "rpc.method_not_found"
  | "rpc.invalid_input"
  | "rpc.invalid_output"
  | "rpc.internal",
  never
>
pub type ErrorName = String /* M extends {
  readonly errors: infer Errors extends ErrorMap
}
  ? Exclude<keyof Errors & string, `rpc.${string}`>
  : never */; // original: type ErrorName = M extends {
  readonly errors: infer Errors extends ErrorMap
}
  ? Exclude<keyof Errors & string, `rpc.${string}`>
  : never
pub type HandlerErrorFor = String /* Simplify<
  {
    readonly type: Name
    readonly message: string
    readonly [HandlerErrorTypeId]: true
  } & ErrorData<HandlerOutput<ErrorSchema<M, Name>>>
> */; // original: type HandlerErrorFor = Simplify<
  {
    readonly type: Name
    readonly message: string
    readonly [HandlerErrorTypeId]: true
  } & ErrorData<HandlerOutput<ErrorSchema<M, Name>>>
>
pub type HandlerError = String /* {
  readonly [Name in ErrorName<M>]: HandlerErrorFor<M, Name>
}[ErrorName<M>] */; // original: type HandlerError = {
  readonly [Name in ErrorName<M>]: HandlerErrorFor<M, Name>
}[ErrorName<M>]
pub type MethodErrorFor = String /* Simplify<
  {
    readonly type: Name
    readonly message: string
  } & ErrorData<Output<ErrorSchema<M, Name>>>
> */; // original: type MethodErrorFor = Simplify<
  {
    readonly type: Name
    readonly message: string
  } & ErrorData<Output<ErrorSchema<M, Name>>>
>
pub type MethodError = String /* {
  readonly [Name in ErrorName<M>]: MethodErrorFor<M, Name>
}[ErrorName<M>] */; // original: type MethodError = {
  readonly [Name in ErrorName<M>]: MethodErrorFor<M, Name>
}[ErrorName<M>]
pub type ErrorArguments = String /* [
  type: Name,
  message: string,
  ...data: ErrorDataArguments<HandlerOutput<ErrorSchema<M, Name>>>,
] */; // original: type ErrorArguments = [
  type: Name,
  message: string,
  ...data: ErrorDataArguments<HandlerOutput<ErrorSchema<M, Name>>>,
]
pub type ErrorFactory = String /* <Name extends ErrorName<M>>(
  ...args: ErrorArguments<M, Name>
) => HandlerErrorFor<M, Name> */; // original: type ErrorFactory = <Name extends ErrorName<M>>(
  ...args: ErrorArguments<M, Name>
) => HandlerErrorFor<M, Name>
pub type EventInputData = String /* S extends JsonSchema.JsonSchema
  ? EventDataObject
  : HandlerOutput<S> */; // original: type EventInputData = S extends JsonSchema.JsonSchema
  ? EventDataObject
  : HandlerOutput<S>
pub type EventData = String /* S extends JsonSchema.JsonSchema
  ? EventDataObject
  : Output<S> */; // original: type EventData = S extends JsonSchema.JsonSchema
  ? EventDataObject
  : Output<S>
pub type EventInput = String /* {
  [Name in keyof D["events"] & string]: [name: Name, data: EventInputData<D["events"][Name]["schema"]>]
}[keyof D["events"] & string] */; // original: type EventInput = {
  [Name in keyof D["events"] & string]: [name: Name, data: EventInputData<D["events"][Name]["schema"]>]
}[keyof D["events"] & string]
pub type EventPayload = String /* keyof D["events"] & string> = {
  readonly [K in Name]: EventPayloadFor<D, K>
}[Name] */; // original: type EventPayload = keyof D["events"] & string> = {
  readonly [K in Name]: EventPayloadFor<D, K>
}[Name]

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type EventDataObject = Readonly<Record<string, unknown>>
type EventValueSchema =
  | Schema.Codec<EventDataObject, EventDataObject>
  | StandardSchemaV1<unknown, EventDataObject>
  | (JsonSchema.JsonSchema & { readonly type: "object" })
type PortableEventValueSchema =
  | StandardSchemaV1<unknown, EventDataObject>
  | (JsonSchema.JsonSchema & { readonly type: "object" })








// Effect codecs encode handler results; Standard Schema parses them forward.
type MethodErrors<M extends Method> = M extends {
  readonly errors: infer Errors extends ErrorMap
}
  ? Errors
  : never
type ErrorSchema<M extends Method, Name extends ErrorName<M>> = MethodErrors<M>[Name]
type ErrorData<Data> = unknown extends Data
  ? { readonly data: Data }
  : undefined extends Data
    ? { readonly data?: Data }
    : { readonly data: Data }
type ErrorDataArguments<Data> = unknown extends Data
  ? [data: Data]
  : undefined extends Data
    ? [data?: Data]
    : [data: Data]
type Simplify<A> = { readonly [K in keyof A]: A[K] }
declare const HandlerErrorTypeId: unique symbol



// Keep the event name correlated with its payload even when callers use unions.
type EventPayloadFor<
  D extends Definition,
  Name extends keyof D["events"] & string,
> = Omit<Event.Payload<Event.EphemeralDefinition>, "type" | "data" | "durable" | "location"> & {
  readonly type: `rpc.${D["id"]}.${Name}`
  readonly data: EventData<D["events"][Name]["schema"]>
  readonly location: Location.Ref
}"#;
