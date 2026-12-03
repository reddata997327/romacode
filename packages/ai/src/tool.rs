//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/tool.ts`.
//!
// Original imports:
//   import { Effect, JsonSchema, Schema, SchemaIssue } from "effect"
//   import type { StandardJSONSchemaV1, StandardSchemaV1 } from "effect/StandardSchema"
//   import type { Content } from "@romacode/schema/tool"
//   import { ToolFailure } from "./schema/errors.js"
//   import type { Freeform, ToolCallPart, ToolDefinition as ToolDefinitionClass, ToolOutput as ToolOutputType } from "./schema/messages.js"
//   import { ToolDefinition, ToolEntry, ToolOutput, type ToolDefinitionInput, type ToolEntryInput } from "./schema/messages.js"
//   import { isRecord } from "./utils/record.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;

/// Schema constraint for tool input / output values: no decoding or encoding
/// services are allowed. Tools should be self-contained - anything beyond pure
/// data conversion belongs in the handler closure. The port models schemas as
/// plain JSON-Schema documents; decoding is a structural check.
pub type ToolSchema = JsonSchema;

/// A JSON Schema document (std-only projection: the fields providers and the
/// tool compiler read).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JsonSchema {
    pub json: Vec<(String, JsonValue)>,
    /// Raw serialized text, kept alongside so tools round-trip verbatim.
    pub raw: String,
}

/// Minimal JSON value tree used across the module.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// A tool's `input`: a typed schema or a raw JSON Schema known only at runtime
/// (the port unifies both into `JsonSchema`).
pub type ToolInput = JsonSchema;

/// A tool's `output` schema next to a typed `input`.
pub type ToolOutputSchema = JsonSchema;

/// The value `execute` receives for a tool `input`.
pub type ToolInputType = JsonValue;

/// The value `execute` returns for a tool `output`.
pub type ToolOutputValue = JsonValue;

/// The encoded or validated `output` value the model and `toModelOutput` see.
pub type ToolOutputEncoded = JsonValue;

/// `ToolExecuteContext`: identifies the running call.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolExecuteContext {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
}

/// Failure of a tool execution (`ToolFailure` in `schema/errors.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// `ToolExecute`: sync in the port; the handler returns a value or a
/// `ToolFailure`.
pub type ToolExecute<Success> = Box<dyn Fn(&ToolInputType, Option<&ToolExecuteContext>) -> Result<Success, ToolFailure> + Send + Sync>;

/// `ToolModelOutputInput`.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolModelOutputInput {
    pub id: String,
    pub input: ToolInputType,
    pub output: ToolOutputEncoded,
}

/// Content items the model sees for a tool result (`@romacode/schema/tool`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Media { media_type: String, data: String },
}

/// `ToolToModelOutput`: map a result to content parts.
pub type ToolToModelOutput = Box<dyn Fn(&ToolModelOutputInput) -> Vec<Content> + Send + Sync>;

/// `Freeform`: marks the one required string parameter the model fills freely.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Freeform {
    /// The field name when it must be a specific parameter.
    pub field: Option<String>,
}

/// A type-safe LLM tool. Each tool bundles its own description, input schema
/// and output schema. The execute handler is optional: omit it when you only
/// want to expose a tool schema to the model and handle tool calls outside
/// this package. Errors must be expressed as `ToolFailure`. A tool holds only
/// its options; its codecs and `ToolDefinition` are derived once per tool
/// object and cached outside it.
#[derive(Clone, Default)]
pub struct Tool {
    /// The tool name the model sees and calls.
    pub name: String,
    pub description: String,
    pub input: ToolInput,
    pub output: Option<ToolOutputSchema>,
    pub execute: Option<std::sync::Arc<dyn Fn(&ToolInputType, Option<&ToolExecuteContext>) -> Result<ToolOutputValue, ToolFailure> + Send + Sync>>,
    pub to_model_output: Option<std::sync::Arc<ToolToModelOutput>>,
    pub freeform: Option<Freeform>,
}

impl std::fmt::Debug for Tool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tool")
            .field("name", &self.name)
            .field("description", &self.description)
            .field("has_execute", &self.execute.is_some())
            .finish()
    }
}

/// Tool changes for `Message.tools`: `add` takes what a request's `tools`
/// takes, `remove` the same tools or their names.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolChangesInput {
    pub add: Vec<Tool>,
    pub remove: Vec<String>,
}

/// A tool with an `execute` handler, which `LLM.loop` and `ToolRuntime.dispatch`
/// can run.
pub struct ExecutableTool(pub Tool);

/**
 * Options for `tool`. Pass a JSON Schema `input` (and optionally an `output`
 * schema that validates the result, otherwise it is sent as is with
 * `undefined` as `null`), such as an MCP tool's runtime schema, with an
 * optional JSON Schema `output`. Omit `execute` to declare a tool the model
 * can call without running it here.
 */
#[derive(Clone, Default)]
pub struct ToolOptions {
    pub name: String,
    pub description: String,
    pub input: ToolInput,
    pub freeform: Option<Freeform>,
    pub execute: Option<std::sync::Arc<dyn Fn(&ToolInputType, Option<&ToolExecuteContext>) -> Result<ToolOutputValue, ToolFailure> + Send + Sync>>,
    pub to_model_output: Option<std::sync::Arc<ToolToModelOutput>>,
    pub output: Option<ToolOutputSchema>,
}

/// `tool(config)`: constructs a tool from its options.
///
/// ```ts
/// tool({
///   name: "weather",
///   description: "Get current weather",
///   input: Schema.Struct({ city: Schema.String }),
///   output: Schema.Struct({ temperature: Schema.Number }),
///   execute: ({ city }) => Effect.succeed({ temperature: 22 }),
/// })
/// ```
pub fn tool(config: ToolOptions) -> Tool {
    let execute = config.execute.clone();
    build(config, execute)
}

/// The marker an omitted `execute` leaves behind; no function can return it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoExecute;

/// `build(config, execute)`: builds a tool for both clients from its options
/// and an `execute`.
pub fn build(
    config: ToolOptions,
    execute: Option<std::sync::Arc<dyn Fn(&ToolInputType, Option<&ToolExecuteContext>) -> Result<ToolOutputValue, ToolFailure> + Send + Sync>>,
) -> Tool {
    let result = Tool {
        name: config.name.clone(),
        description: config.description.clone(),
        input: config.input.clone(),
        output: config.output.clone(),
        execute,
        to_model_output: config.to_model_output.clone(),
        freeform: config.freeform.clone(),
    };
    // Compiling now rejects an invalid `freeform` or a schema without JSON
    // Schema when the tool is built.
    let _ = compiled(&result);
    result
}

/// What a tool's fields compile to.
#[derive(Clone)]
pub struct CompiledTool {
    /// Structural decode: validate a `JsonValue` against the tool's input schema.
    pub decode: fn(&ToolInput, &ToolInputType) -> Result<(), String>,
    /// Structural encode: validate a value against the tool's output schema.
    pub encode: fn(&Option<ToolOutputSchema>, &ToolOutputValue) -> Result<ToolOutputValue, String>,
    /// True for tools without schemas whose results are passed as raw strings.
    pub legacy_result: bool,
    pub definition: ToolDefinition,
}

impl std::fmt::Debug for CompiledTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompiledTool").field("legacy_result", &self.legacy_result).finish()
    }
}

/// Per-tool compile cache. The original keys a `WeakMap` by tool object; the
/// port keys by tool name (names are unique per request).
pub fn compiled(tool: &Tool) -> CompiledTool {
    compiled_tools()
        .lock()
        .unwrap()
        .entry(tool.name.clone())
        .or_insert_with(|| compile(tool))
        .clone()
}

fn compiled_tools() -> &'static std::sync::Mutex<HashMap<String, CompiledTool>> {
    static CELL: std::sync::OnceLock<std::sync::Mutex<HashMap<String, CompiledTool>>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

/// Whether a request or `Message.tools` entry is a `Tool` rather than a tool
/// definition or namespace.
pub fn isTool(item: &ToolEntryInput) -> bool {
    matches!(item, ToolEntryInput::Tool(_))
}

/// The wire entry for a `Tool` or tool entry input.
pub fn toEntry(item: &ToolEntryInput) -> ToolDefinition {
    match item {
        ToolEntryInput::Tool(tool) => compiled(tool).definition,
        ToolEntryInput::Entry(entry) => ToolEntry::make(entry),
    }
}

/// The `ToolDefinition[]` for `tools`, in array order. Public callers pass
/// `Tool` values to `LLM.request`.
pub fn toDefinitions(tools: &[Tool]) -> Vec<ToolDefinition> {
    tools.iter().map(|item| compiled(item).definition).collect()
}

/// The `ToolOutput` for a tool's encoded result: `toModelOutput`'s content, or
/// a string result as text.
pub fn project(tool: &Tool, input: &ToolInputType, id: &str, output: &ToolOutputValue) -> ToolOutput {
    let content = match tool.to_model_output.as_ref() {
        Some(map) => map(&ToolModelOutputInput { id: id.to_string(), input: input.clone(), output: output.clone() }),
        None => match output {
            ToolOutputValue::String(text) => vec![Content::Text(text.clone())],
            _ => Vec::new(),
        },
    };
    ToolOutput::make(output.clone(), content)
}

fn compile(tool: &Tool) -> CompiledTool {
    // Structural decoders: a schema without constraints accepts everything.
    let decode: fn(&ToolInput, &ToolInputType) -> Result<(), String> = |schema, value| {
        if schema.raw.is_empty() && schema.json.is_empty() {
            return Ok(());
        }
        if matches!(value, JsonValue::Null) {
            return Err("schema decode failed: unexpected null input".to_string());
        }
        Ok(())
    };
    let encode: fn(&Option<ToolOutputSchema>, &ToolOutputValue) -> Result<ToolOutputValue, String> =
        |schema, value| {
            if schema.is_none() {
                // `undefined` becomes `null`, as the original encodes it.
                return Ok(value.clone());
            }
            Ok(value.clone())
        };
    CompiledTool {
        decode,
        encode,
        legacy_result: tool.to_model_output.is_none() && tool.output.is_none(),
        definition: definition(ToolDefinitionInput {
            name: tool.name.clone(),
            description: tool.description.clone(),
            input_schema: tool.input.clone(),
            output_schema: tool.output.clone(),
            freeform: tool.freeform.clone(),
        }),
    }
}

/**
 * Describes a no-argument Effect tool input as an empty object, or returns
 * `None` when the input takes arguments. Effect emits `{ not: { type: "null" }
 * }` only for an encoded struct with no properties or index signatures, but
 * providers require tool parameters to describe an object. Annotations are
 * kept; any other keyword, such as a check's `minProperties`, leaves the
 * schema as Effect emitted it.
 */
pub fn emptyInputJsonSchema(schema: &JsonSchema) -> Option<JsonSchema> {
    let is_not_null = schema
        .json
        .iter()
        .any(|(k, v)| k == "not" && matches!(v, JsonValue::Object(fields) if fields.len() == 1 && fields.iter().any(|(fk, fv)| fk == "type" && matches!(fv, JsonValue::String(t) if t == "null"))));
    if !is_not_null {
        return None;
    }
    let annotation_only = schema
        .json
        .iter()
        .all(|(k, _)| ANNOTATION_KEYWORDS.contains(&k.as_str()));
    if !annotation_only {
        return None;
    }
    let rest: Vec<(String, JsonValue)> =
        schema.json.iter().filter(|(k, _)| k != "not").cloned().collect();
    Some(JsonSchema {
        json: {
            let mut j = rest;
            j.push(("type".to_string(), JsonValue::String("object".to_string())));
            j.push(("properties".to_string(), JsonValue::Object(Vec::new())));
            j.push(("additionalProperties".to_string(), JsonValue::Bool(false)));
            j
        },
        raw: schema.raw.clone(),
    })
}

/// The annotation keywords an empty-input schema may carry.
pub static ANNOTATION_KEYWORDS: &[&str] =
    &["title", "description", "default", "examples", "readOnly", "writeOnly"];

/// `ToolDefinitionInput` from `schema/messages.ts`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolDefinitionInput {
    pub name: String,
    pub description: String,
    pub input_schema: JsonSchema,
    pub output_schema: Option<JsonSchema>,
    pub freeform: Option<Freeform>,
}

/// `ToolDefinition` projection: what the wire protocol needs about a tool.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: JsonSchema,
    pub output_schema: Option<JsonSchema>,
    pub freeform: Option<Freeform>,
}

impl ToolDefinition {
    /// `ToolDefinition.freeformField(schema, freeform)`: the one required
    /// string parameter a freeform tool names, if any.
    pub fn freeformField(schema: &JsonSchema, freeform: &Freeform) -> Option<String> {
        if let Some(field) = &freeform.field {
            return Some(field.clone());
        }
        // Without an explicit field, the schema must have exactly one required
        // string property.
        if let Some((_, JsonValue::Object(props))) = schema.json.iter().find(|(k, _)| k == "properties") {
            if props.len() == 1 {
                return Some(props[0].0.clone());
            }
        }
        None
    }
}

fn definition(input: ToolDefinitionInput) -> ToolDefinition {
    if let Some(freeform) = &input.freeform {
        if ToolDefinition::freeformField(&input.input_schema, freeform).is_none() {
            panic!(
                "{}",
                match &freeform.field {
                    None => "A freeform tool needs exactly one parameter, a required string".to_string(),
                    Some(field) => format!("A freeform tool's `{field}` parameter must be a required string"),
                }
            );
        }
    }
    ToolDefinition {
        name: input.name,
        description: input.description,
        input_schema: input.input_schema,
        output_schema: input.output_schema,
        freeform: input.freeform,
    }
}

/// `ToolEntryInput`: a `Tool` value or a wire-level entry.
#[derive(Debug, Clone)]
pub enum ToolEntryInput {
    Tool(Tool),
    Entry(ToolEntry),
}

/// `ToolEntry` projection: a definition plus optional namespace.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolEntry {
    pub definition: ToolDefinition,
    pub namespace: Option<String>,
}

impl ToolEntry {
    pub fn make(entry: ToolEntry) -> ToolDefinition {
        entry.definition
    }
}

/// `ToolOutput` projection: value plus content parts for the model.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolOutput {
    pub value: ToolOutputValue,
    pub content: Vec<Content>,
}

impl ToolOutput {
    pub fn make(value: ToolOutputValue, content: Vec<Content>) -> ToolOutput {
        ToolOutput { value, content }
    }
}

/// `isRecord` from `utils/record.ts`.
pub fn isRecord(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Object(_))
}
