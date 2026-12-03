//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/tool.ts`.
//!
//! Original imports:
//!   export * as Tool from "./tool.js"
//!   import { Effect, JsonSchema, Schema } from "effect"
//!   import type { StandardSchemaV1 } from "@standard-schema/spec"
//!   import type { Agent } from "./agent.js"
//!   import type { Automation } from "./automation.js"
//!   import type { Session } from "./session.js"
//!   import type { SessionMessage } from "./session-message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Metadata and value schemas
// ---------------------------------------------------------------------------

/// `Tool.Metadata` - `Readonly<Record<string, any>>`.
pub type Metadata = Vec<(String, JsonValue)>;

/// Opaque JSON value used for `Schema.Record` / `Schema.Any` fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum JsonValue {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// `Tool.ValueSchema` - the accepted input/output schema forms: an Effect
/// codec, a Standard Schema v1 validator, or a raw JSON Schema document.
/// This mirror keeps it opaque; a JSON Schema document is the concrete form.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ValueSchema {
    /// Raw JSON Schema document (or an opaque serialization of a codec).
    pub json_schema: JsonValue,
}

// ---------------------------------------------------------------------------
// Freeform wire encoding
// ---------------------------------------------------------------------------

/// Optional wire encoding of a tool's single required string field. Execution
/// still receives the object.
///
/// `field` names that required string field, so the tool can have other
/// parameters. Models that take raw text then set those on an optional first
/// line, which the AI package describes and parses; the format constrains the rest.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Freeform {
    #[default]
    Text { field: Option<String> },
    Regex { pattern: String, field: Option<String> },
    Lark { grammar: String, field: Option<String> },
}

impl Freeform {
    /// Tag value (`Tool.FreeformFormat` member).
    pub fn format(&self) -> &'static str {
        match self {
            Freeform::Text { .. } => "text",
            Freeform::Regex { .. } => "regex",
            Freeform::Lark { .. } => "lark",
        }
    }
}

/// `Tool.FreeformFormat`: "text" | "regex" | "lark".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FreeformFormat {
    #[default]
    Text,
    Regex,
    Lark,
}

impl FreeformFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            FreeformFormat::Text => "text",
            FreeformFormat::Regex => "regex",
            FreeformFormat::Lark => "lark",
        }
    }

    pub fn parse(value: &str) -> Option<FreeformFormat> {
        match value {
            "text" => Some(FreeformFormat::Text),
            "regex" => Some(FreeformFormat::Regex),
            "lark" => Some(FreeformFormat::Lark),
            _ => None,
        }
    }
}

/// `Tool.CallID`.
pub type CallID = String;

// ---------------------------------------------------------------------------
// Context / Calls / Namespace / Options
// ---------------------------------------------------------------------------

/// `Tool.Context` - everything a tool execution receives beyond its input.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Context {
    pub sessionID: String,
    pub agent: String,
    pub messageID: String,
    pub id: CallID,
    /// The original carries an `(update: Metadata) => Effect<void>` callback.
    /// In this std-only mirror progress updates are buffered.
    pub progress_updates: Vec<Metadata>,
    /// Completes when the user asks the call to stop. A tool that awaits it
    /// can stop its work and fail with what it has; a tool that does not is
    /// interrupted.
    pub cancel: bool,
    /// True when the tool is invoked from inside Code Mode (`execute`).
    pub codemode: Option<bool>,
    /// Set when an automation's code makes the call. No model waits on it,
    /// and nobody hears about work it leaves running, so a tool must finish
    /// its work within the call.
    pub automation_id: Option<String>,
    /// Calls other tools from inside this one.
    pub tool: Calls,
}

/// `Tool.Calls` - nested tool invocation surface.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Calls {
    /// Recorded `(name, input)` pairs of calls made from inside this call:
    /// the same input checks and `execute` hooks as a call the model makes,
    /// failing with the tool's error.
    pub made: Vec<NestedCall>,
}

/// A recorded nested tool call.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NestedCall {
    pub name: String,
    pub input: JsonValue,
}

/// `Tool.Namespace`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Namespace {
    pub name: String,
    pub description: String,
}

/// `Tool.Options.codemode` configuration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CodeModeOptions {
    pub pinned: Option<bool>,
    pub description: Option<String>,
    pub input: Option<ValueSchema>,
    pub output: Option<ValueSchema>,
    /// Safe to interrupt at a Code Mode suspend and run again on resume with
    /// the same key. Set it only for tools whose execution has no side
    /// effects, or whose repeated execution is harmless.
    pub idempotent: Option<bool>,
}

/// `Tool.Options`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub namespace: Option<String>,
    pub codemode: Option<CodeModeChoice>,
    /// @deprecated Use `codemode.pinned` instead. Removed in the next minor.
    pub pinned: Option<bool>,
}

/// `codemode` accepts a boolean or a full configuration object.
#[derive(Debug, Clone, PartialEq)]
pub enum CodeModeChoice {
    Bool(bool),
    Config(CodeModeOptions),
}

impl Default for CodeModeChoice {
    fn default() -> Self {
        CodeModeChoice::Bool(true)
    }
}

// ---------------------------------------------------------------------------
// Error / Content / Result / Info
// ---------------------------------------------------------------------------

/// `Tool.Error` - tagged error `Tool.Error`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Error {
    pub message: String,
    /// Optional defect value (opaque in the original).
    pub error: Option<JsonValue>,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// `Tool.TextContent`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextContent {
    /// Always `"text"`.
    pub text: String,
}

/// `Tool.FileContent`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileContent {
    pub uri: String,
    pub mime: String,
    pub name: Option<String>,
}

/// `Tool.Content` tagged union.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text(TextContent),
    File(FileContent),
}

impl Default for Content {
    fn default() -> Self {
        Content::Text(TextContent::default())
    }
}

impl Content {
    pub fn kind(&self) -> &'static str {
        match self {
            Content::Text(_) => "text",
            Content::File(_) => "file",
        }
    }
}

/// `Tool.Result` - what a tool execution resolves with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Result {
    /// Structured output value, when the tool declares an output schema.
    pub output: Option<JsonValue>,
    /// Human-facing content: a single string or a list of content parts.
    pub content: Option<ContentBody>,
    pub metadata: Option<Metadata>,
}

/// `string | ReadonlyArray<Content>` for `Result.content`.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentBody {
    Text(String),
    Parts(Vec<Content>),
}

impl Default for ContentBody {
    fn default() -> Self {
        ContentBody::Text(String::new())
    }
}

/// `Tool.Info` - a registered tool definition. The original is generic over
/// input/output schemas; this mirror erases them to `ValueSchema` / `JsonValue`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub name: String,
    pub input: ValueSchema,
    pub freeform: Option<Freeform>,
    pub description: String,
    pub output: Option<ValueSchema>,
    pub options: Option<Options>,
}

impl Info {
    /// Validation sketch for `Tool.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("tool name must not be empty".to_string());
        }
        if self.description.is_empty() {
            return Err(format!("tool {} must describe itself", self.name));
        }
        if let Some(freeform) = &self.freeform {
            if let Freeform::Regex { pattern, .. } = freeform {
                if pattern.is_empty() {
                    return Err("freeform regex pattern must not be empty".to_string());
                }
            }
        }
        Ok(())
    }
}
