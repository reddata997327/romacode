//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/src/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type JsonValue = String /* | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue } */; // original: type JsonValue = | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue }
pub type CassetteMetadata = String /* Readonly<Record<string, JsonValue>> */; // original: type CassetteMetadata = Readonly<Record<string, JsonValue>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestSnapshot {
    pub method: String,
    pub url: String,
    pub headers: String /* Record<string, string> */,
    pub body: String,
}
pub type RequestMatcher = String /* (incoming: RequestSnapshot, recorded: RequestSnapshot) => boolean */; // original: type RequestMatcher = (incoming: RequestSnapshot, recorded: RequestSnapshot) => boolean
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RedactOptions {
    pub headers: Option<String /* ReadonlyArray<string> */>,
    pub allowRequestHeaders: Option<String /* ReadonlyArray<string> */>,
    pub allowResponseHeaders: Option<String /* ReadonlyArray<string> */>,
    pub queryParameters: Option<String /* ReadonlyArray<string> */>,
    pub jsonFields: Option<String /* ReadonlyArray<string> */>,
    pub url: Option<String /* (url: string) => string */>,
    pub body: Option<String /* (body: string) => string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecorderOptions {
    pub directory: Option<String>,
    pub metadata: Option<CassetteMetadata>,
    pub redact: Option<RedactOptions>,
    pub match: Option<RequestMatcher>,
}
pub type SocketRecorderOptions = String /* Omit<RecorderOptions, "match"> */; // original: type SocketRecorderOptions = Omit<RecorderOptions, "match">

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** JSON-compatible cassette metadata value. */
/** Additional JSON metadata stored with a cassette. */
/** The normalized HTTP request representation used for matching. */


/** Returns whether an incoming HTTP request matches a recorded request. */
/** Additive redaction and header-preservation policy. */


/** Options shared by HTTP recorder layers. */


/** Recorder configuration for Effect socket and WebSocket layers. */"#;
