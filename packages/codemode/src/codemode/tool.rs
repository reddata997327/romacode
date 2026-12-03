//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/tool.ts`.
//!
// Original imports:
//   import { Effect, Schema } from "effect"
//   import type { Namespace } from "./namespace.js"
//   import type { Tools } from "./tools.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::codemode::codemode::DataValue;

/**
 * JSON Schema subset for model-visible signatures. CodeMode does not validate
 * values against these schemas.
 */
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JsonSchema {
    pub type_: Option<OneOrMany>,
    pub enum_: Option<Vec<DataValue>>,
    pub const_: Option<DataValue>,
    pub anyOf: Option<Vec<JsonSchema>>,
    pub oneOf: Option<Vec<JsonSchema>>,
    pub allOf: Option<Vec<JsonSchema>>,
    pub not: Option<Box<JsonSchema>>,
    pub properties: Option<Vec<(String, JsonSchema)>>,
    pub required: Option<Vec<String>>,
    pub items: Option<Box<JsonSchema>>,
    pub additionalProperties: Option<BoolOrSchema>,
    pub description: Option<String>,
    pub default: Option<DataValue>,
    pub format: Option<String>,
    pub deprecated: Option<bool>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub exclusiveMinimum: Option<f64>,
    pub exclusiveMaximum: Option<f64>,
    pub multipleOf: Option<f64>,
    pub minLength: Option<u64>,
    pub maxLength: Option<u64>,
    pub pattern: Option<String>,
    pub minItems: Option<u64>,
    pub maxItems: Option<u64>,
    pub uniqueItems: Option<bool>,
    pub $ref: Option<String>,
    pub $defs: Option<Vec<(String, JsonSchema)>>,
    pub definitions: Option<Vec<(String, JsonSchema)>>,
}

/// `string | ReadonlyArray<string>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

/// `boolean | JsonSchema`.
#[derive(Debug, Clone, PartialEq)]
pub enum BoolOrSchema {
    Bool(bool),
    Schema(JsonSchema),
}

/// Either a validating schema or a render-only JSON Schema document. The port
/// represents both as documents; validation is host-side.
#[derive(Debug, Clone, PartialEq)]
pub enum SchemaType {
    JsonSchema(JsonSchema),
    /// A decoder backed by a validation closure.
    Decoder(std::rc::Rc<dyn Fn(&DataValue) -> Result<(), String>>),
}

/// Context passed to a tool call: its stable idempotency key
/// (`<runId>:<callId>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolContext {
    pub key: String,
}

/// `ExecuteFn`: a tool body.
pub type ExecuteFn = Box<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>;

/**
 * A tool execution wrapper for idempotent work that is safe to run again. If
 * a suspend lands while the call is running, the VM interrupts it without
 * firing `tool.after`, keeps the call queued in the snapshot, and re-runs it
 * on resume with the same `key` without double-counting against
 * `maxToolCalls`.
 */
#[derive(Clone)]
pub struct Idempotent {
    pub execute: std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>,
}

impl std::fmt::Debug for Idempotent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Idempotent").finish()
    }
}

/// Tag of an idempotent wrapper, kept from the wire surface.
pub const CODE_MODE_IDEMPOTENT: &str = "CodeModeIdempotent";

/**
 * Options for `Tool.durable`: `start` begins the work under `key` and returns
 * JSON `data` saved in the snapshot; `wait` connects to the running work and
 * waits for its output; `cancel` stops the work when the run is interrupted
 * for real or ends, never when it is suspended. `wait` is not tied to the
 * program's JS `await`: the VM calls `wait` right after `start` returns, and
 * again for every `started` call right at resume, whatever the program does
 * with the promise.
 */
#[derive(Clone)]
pub struct DurableOptions {
    pub start: std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>,
    pub wait: std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>,
    pub cancel: std::rc::Rc<dyn Fn(&DataValue) -> Result<(), String>>,
}

/// A tool execution wrapper for work that keeps running across a suspend and
/// reconnects through its JSON data.
#[derive(Clone)]
pub struct Durable {
    pub start: std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>,
    pub wait: std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>,
    pub cancel: std::rc::Rc<dyn Fn(&DataValue) -> Result<(), String>>,
}

impl std::fmt::Debug for Durable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Durable").finish()
    }
}

/// Tag of a durable wrapper.
pub const CODE_MODE_DURABLE: &str = "CodeModeDurable";

/// How a tool's `execute` runs.
#[derive(Clone)]
pub enum Execute {
    Plain(std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>),
    Idempotent(Idempotent),
    Durable(Durable),
}

/// Executable tool exposed through CodeMode's `tools` object.
#[derive(Clone)]
pub struct Tool {
    pub description: String,
    pub input: SchemaType,
    /**
     * The tool's input is one required string field that programs pass
     * directly, as in `tools.patch("...")`. The object form still works, and
     * the executor receives the object either way.
     */
    pub freeform: Option<bool>,
    pub output: Option<SchemaType>,
    pub execute: Execute,
}

impl std::fmt::Debug for Tool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tool")
            .field("description", &self.description)
            .field("freeform", &self.freeform)
            .finish()
    }
}

/// Tag of a declared tool.
pub const CODE_MODE_TOOL: &str = "CodeModeTool";

/// `isTool(value)`: whether a `tools.*` entry is a declared tool rather than a
/// namespace or nested table.
pub fn isTool(value: Option<&Tool>) -> bool {
    value.is_some()
}

/// Marks a tool's `execute` function as safe to interrupt on suspend and
/// re-run on resume with the same key.
pub fn idempotent(
    execute: std::rc::Rc<dyn Fn(&DataValue, &ToolContext) -> Result<DataValue, String>>,
) -> Execute {
    Execute::Idempotent(Idempotent { execute })
}

/// Wraps a tool's execution as `start`, `wait`, and `cancel` so work started
/// before a suspend keeps running and reconnects through its JSON data on
/// resume.
pub fn durable(options: DurableOptions) -> Execute {
    Execute::Durable(Durable { start: options.start, wait: options.wait, cancel: options.cancel })
}

/// Options for declaring one CodeMode tool.
pub struct Options {
    pub description: String,
    pub input: SchemaType,
    pub freeform: Option<bool>,
    pub output: Option<SchemaType>,
    pub execute: Execute,
}

/**
 * Declares one schema-described tool available to a CodeMode program through
 * `tools.*`. Validating schemas check values; JSON Schemas only shape the
 * model-visible signature. Without `output`, results are exposed as `void`.
 * Hosts remain responsible for durable side effects.
 */
pub fn make(options: Options) -> Tool {
    Tool {
        description: options.description,
        input: options.input,
        freeform: options.freeform.filter(|f| *f),
        output: options.output,
        execute: options.execute,
    }
}
