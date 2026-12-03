//! Rust counterpart of the TypeScript module `romacode/packages/core/src/form.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Form } from "@romacode/schema/form"
//   import { Cache, Context, Deferred, Duration, Effect, Exit, Layer, Option, Schema } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Bus } from "./bus.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Form.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const Info_SOURCE: &str = r#"Form.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
pub const Field_SOURCE: &str = r#"Form.Field"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Field = String /* Form.Field */; // original: type Field = Form.Field
pub const Fields_SOURCE: &str = r#"Form.Fields"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Fields = String /* Form.Fields */; // original: type Fields = Form.Fields
pub const When_SOURCE: &str = r#"Form.When"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type When = String /* Form.When */; // original: type When = Form.When
pub const State_SOURCE: &str = r#"Form.State"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type State = String /* typeof State.Type */; // original: type State = typeof State.Type
pub type TerminalState = String /* Exclude<State, { readonly status: "pending" }> */; // original: type TerminalState = Exclude<State, { readonly status: "pending" }>
pub const Answer_SOURCE: &str = r#"Form.Answer"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Answer = String /* typeof Answer.Type */; // original: type Answer = typeof Answer.Type
pub const Reply_SOURCE: &str = r#"Form.Reply"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Reply = String /* typeof Reply.Type */; // original: type Reply = typeof Reply.Type
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct AlreadySettledError {
}

impl AlreadySettledError {
}
#[derive(Debug, Clone, Default)]
pub struct AlreadyExistsError {
}

impl AlreadyExistsError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidAnswerError {
}

impl InvalidAnswerError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidFormError {
}

impl InvalidFormError {
}
pub type CreateInput = String /* Omit<Form.Info, "id"> & { readonly id?: ID } */; // original: type CreateInput = Omit<Form.Info, "id"> & { readonly id?: ID }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReplyInput {
    pub id: ID,
    pub answer: Answer,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelOptions {
    pub message: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListInput {
    pub sessionID: Option<String /* Form.Info["sessionID"] */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub close: String /* Effect.Effect<void> */,
    pub create: String /* (input: CreateInput) => Effect.Effect<Info, AlreadyExistsError | InvalidFormError> */,
    pub ask: String /* (input: CreateInput) => Effect.Effect<TerminalState, AlreadyExistsError | InvalidFormError> */,
    pub get: String /* (id: ID) => Effect.Effect<Info, NotFoundError> */,
    pub list: String /* (input?: ListInput) => Effect.Effect<ReadonlyArray<Info>> */,
    pub state: String /* (id: ID) => Effect.Effect<State, NotFoundError> */,
    pub reply: String /* (input: ReplyInput) => Effect.Effect<void, AlreadySettledError | InvalidAnswerError | NotFoundError> */,
    pub cancel: String /* (id: ID, options?: CancelOptions) => Effect.Effect<void, AlreadySettledError | NotFoundError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layer_SOURCE: &str = r#"Layer.effect(
  Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    let closed = false
    const forms = yield* Cache.makeWith<ID, Entry>(
      () => Effect.die(new Error("Form cache must be used via set/getSuccess, never get")),
      {
        capacity: Number.MAX_SAFE_INTEGER,
        timeToLive: (exit) =>
          Exit.isSuccess(exit) && exit.value.state.status === "pending" ? Duration.infinity : RETENTION,
      },
    )

    const requireEntry = Effect.fn("Form.requireEntry")((id: ID) =>
      Cache.getSuccess(forms, id).pipe(
        Effect.flatMap((entry) => Effect.fromOption(entry, () => new NotFoundError({ id }))),
      ),
    )

    const create = Effect.fn("Form.create")((input: CreateInput) =>
      Effect.uninterruptible(
        Effect.gen(function* () {
          const id = input.id ?? ID.create()
          const existing = yield* Cache.getSuccess(forms, id)
          if (Option.isSome(existing)) return yield* new AlreadyExistsError({ id })
          const invalid = validateFields(input.fields)
          if (invalid) return yield* new InvalidFormError({ message: invalid })
          const form: Info = {
            id,
            sessionID: input.sessionID,
            title: input.title,
            ...(input.metadata === undefined ? {} : { metadata: input.metadata }),
            fields: input.fields,
          }
          const entry: Entry = {
            form,
            state: { status: "pending" },
            deferred: yiel ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer, deps: [Bus.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn validateAnswer(_form: String /* ReadonlyArray<Form.Field> */, _answer: Answer) {
    // const fields = new Map(form.map((field) => [field.key, field] as const))
    //   for (const key of Object.keys(answer)) {
    //     if (!fields.has(key)) return `Unknown form field: ${key}`
    //   }
    //   for (const field of form) {
    //     const value = answer[field.key]
    //     if (field.type === "external") {
    //       if (value !== true) return `External form field must be acknowledged: ${field.key}`
    //       continue
    //     }
    //     const active = isActive(field, answer)
    //     if (value === undefined) {
    //       if (field.required && active) return `Missing required form field: ${field.key}`
    //       continue
    //     }
    //     if (!active) return `Form field is not active: ${field.key}`
    //     const invalid = validateField(field, value)
    //     if (invalid) return invalid
    //   }
}
pub fn validateFields(_fields: String /* ReadonlyArray<Form.Field> */) {
    // if (fields.length === 0) return "Form must have at least one field"
    //   const earlier = new Map<string, InputField>()
    //   const keys = new Set<string>()
    //   for (const field of fields) {
    //     if (keys.has(field.key)) return `Duplicate form field key: ${field.key}`
    //     keys.add(field.key)
    //     if (field.type === "external") continue
    //     for (const when of field.when ?? []) {
    //       const target = earlier.get(when.key)
    //       if (!target) return `Form field condition must reference an earlier field: ${field.key} -> ${when.key}`
    //       const invalid = validateWhen(when, target)
    //       if (invalid) return `${invalid}: ${field.key} -> ${when.key}`
    //     }
    //     earlier.set(field.key, field)
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const RETENTION = Duration.minutes(10)

) {
  override get message() {
    return `Form not found: ${this.id}`
  }
}

) {
  override get message() {
    return `Form already settled: ${this.id}`
  }
}

) {
  override get message() {
    return `Form already exists: ${this.id}`
  }
}

) {}

) {}











interface Entry {
  readonly form: Info
  readonly state: State
  readonly deferred: Deferred.Deferred<TerminalState>
}



type InputField = Exclude<Form.Field, Form.ExternalField>

function isActive(field: InputField, answer: Answer) {
  if (!field.when) return true
  return field.when.every((when) => matches(when, answer[when.key]))
}

// An unanswered referenced field makes the condition false for both ops. Combined with inactive
// fields being unanswerable, this cascades: hiding a field falsifies every condition referencing it.
function matches(when: Form.When, value: Form.Value | undefined) {
  if (value === undefined) return false
  const hit = Array.isArray(value) ? value.some((item) => item === when.value) : value === when.value
  return when.op === "eq" ? hit : !hit
}

// Create-time validation of `when` references: each condition must point at an earlier field,
// carry a value matching that field's type, and use a declared option when the field's options
// are closed. Rejecting these at creation surfaces authoring mistakes to the caller instead of
// silently never matching.


function validateWhen(when: Form.When, target: InputField) {
  if (target.type === "boolean") {
    if (typeof when.value !== "boolean") return "Form field condition value must be a boolean"
    return
  }
  if (target.type === "number" || target.type === "integer") {
    if (typeof when.value !== "number") return "Form field condition value must be a number"
    return
  }
  // string and multiselect targets both compare against string values
  if (typeof when.value !== "string") return "Form field condition value must be a string"
  const closed = target.type === "multiselect" ? !target.custom : target.options !== undefined && !target.custom
  if (closed && !target.options?.some((option) => option.value === when.value)) {
    return "Form field condition value must be one of the field's options"
  }
}

function validateField(field: InputField, value: Form.Value): string | undefined {
  if (field.type === "string") {
    if (typeof value !== "string") return `Expected string for form field: ${field.key}`
    if (field.required && value.length === 0) return `Missing required form field: ${field.key}`
    if (field.minLength !== undefined && value.length < field.minLength) return `Form field is too short: ${field.key}`
    if (field.maxLength !== undefined && value.length > field.maxLength) return `Form field is too long: ${field.key}`
    if (field.pattern !== undefined) {
      try {
        if (!new RegExp(field.pattern).test(value)) return `Form field does not match pattern: ${field.key}`
      } catch {
        return `Form field has invalid pattern: ${field.key}`
      }
    }
    if (field.format === "email" && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value))
      return `Expected email for form field: ${field.key}`
    if (field.format === "uri" && !URL.canParse(value)) return `Expected URI for form field: ${field.key}`
    if (field.format === "date" && !isDate(value)) return `Expected date for form field: ${field.key}`
    if (field.format === "date-time" && !isDateTime(value)) return `Expected date-time for form field: ${field.key}`
    if (field.options && !field.custom && !field.options.some((option) => option.value === value)) {
      return `Invalid option for form field: ${field.key}`
    }
    return
  }
  if (field.type === "number" || field.type === "integer") {
    if (typeof value !== "number" || !Number.isFinite(value)) return `Expected number for form field: ${field.key}`
    if (field.type === "integer" && !Number.isInteger(value)) return `Expected integer for form field: ${field.key}`
    if (field.minimum !== undefined && value < field.minimum) return `Form field is too small: ${field.key}`
    if (field.maximum !== undefined && value > field.maximum) return `Form field is too large: ${field.key}`
    return
  }
  if (field.type === "boolean") {
    if (typeof value !== "boolean") return `Expected boolean for form field: ${field.key}`
    return
  }
  if (field.type === "multiselect") {
    if (!isStringArray(value)) return `Expected string array for form field: ${field.key}`
    if (field.required && value.length === 0) return `Missing required form field: ${field.key}`
    if (field.minItems !== undefined && value.length < field.minItems)
      return `Too few selections for form field: ${field.key}`
    if (field.maxItems !== undefined && value.length > field.maxItems)
      return `Too many selections for form field: ${field.key}`
    if (!field.custom && value.some((item) => !field.options.some((option) => option.value === item))) {
      return `Invalid option for form field: ${field.key}`
    }
  }
}

function isStringArray(value: Form.Value): value is ReadonlyArray<string> {
  return Array.isArray(value) && value.every((item): item is string => typeof item === "string")
}

function isDate(value: string) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false
  const date = new Date(`${value}T00:00:00.000Z`)
  return !Number.isNaN(date.getTime()) && date.toISOString().slice(0, 10) === value
}

function isDateTime(value: string) {
  return !Number.isNaN(new Date(value).getTime())
}"#;
