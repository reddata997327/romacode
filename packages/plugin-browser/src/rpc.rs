//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/rpc.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Rpc } from "@romacode/schema/rpc"
//   import { Session } from "@romacode/schema/session"
//   import { optional } from "@romacode/schema/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FailureCodeItem {
    pub unmet: String,
    pub documentChanged: String,
    pub staleRef: String,
    pub previewUnavailable: String,
    pub signInRequired: String,
}

pub fn FailureCode() -> Vec<FailureCodeItem> {
    vec![
        FailureCodeItem { unmet: "condition_unmet", documentChanged: "document_changed", staleRef: "stale_ref", previewUnavailable: "preview_unavailable", signInRequired: "sign_in_required" },
    ]
}
pub fn extensionOrigin(_input: String) {
    // if (!URL.canParse(input)) return false
    //   const url = new URL(input)
    //   const protocol =
    //     url.protocol === "blob:" && URL.canParse(url.pathname) ? new URL(url.pathname).protocol : url.protocol
    //
    //   return /^(?:chrome|moz|safari-web|ms-browser)-extension:$|^extension:$/.test(protocol)
}
pub fn extensionPageRefusal(_url: String) {
    // return `Agent browser tools cannot open extension pages such as ${url}: an extension page runs with that extension's privileges. Ask the user to open it from the extensions menu.`
}
pub fn loopbackAddress(_value: String) {
    // return /^(?:(?:[a-z\d-]+\.)*localhost|127(?:\.\d{1,3}){3}|\[::1\])(?::\d+)?(?:[/?#]|$)/i.test(value)
}
pub fn matchesURL(_url: String, _pattern: String) {
    // if (!pattern.includes("*")) return url.includes(pattern)
    //   const parts = pattern.split(/\*+/)
    //   const first = parts.shift() ?? ""
    //   const last = parts.pop() ?? ""
    //   if (!url.startsWith(first) || !url.endsWith(last)) return false
    //   let offset = first.length
    //   for (const part of parts) {
    //     const found = url.indexOf(part, offset)
    //     if (found < 0) return false
    //     offset = found + part.length
    //   }
    //   return offset + last.length <= url.length
}
pub const MAX_FILE_BYTES_SOURCE: &str = r#"5 * 1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TUNNEL_CHUNK_BYTES_SOURCE: &str = r#"64 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_TEXT_SOURCE: &str = r#"100_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_WAIT_MS_SOURCE: &str = r#"30_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TabID_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^tab_[a-f0-9-]{36}$/u))
  .pipe(Schema.brand("Browser.TabID"))
  .annotate({ identifier: "Browser.TabID" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TabID = String /* typeof TabID.Type */; // original: type TabID = typeof TabID.Type
pub const Ref_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^@?e[1-9][0-9]*$/u))
  .pipe(Schema.brand("Browser.Ref"))
  .annotate({ identifier: "Browser.Ref" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Ref = String /* typeof Ref.Type */; // original: type Ref = typeof Ref.Type
pub const FileID_SOURCE: &str = r#"fileID.annotate({ identifier: "Browser.FileID" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FileID = String /* typeof FileID.Type */; // original: type FileID = typeof FileID.Type
pub type Tab = String; // original interface had only unsupported members
pub const Tab_SOURCE: &str = r#"Schema.Struct({
  id: TabID,
  url: Schema.String.check(Schema.isMaxLength(16_384)),
  title: short,
  loading: Schema.Boolean,
  loadError: optional(short),
  canGoBack: Schema.Boolean,
  canGoForward: Schema.Boolean,
  generation: count,
}).annotate({ identifier: "Browser.Tab" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type State = String; // original interface had only unsupported members
pub const State_SOURCE: &str = r#"Schema.Struct({ tabs: Schema.Array(Tab), focusedTabID: Schema.NullOr(TabID) }).annotate({
  identifier: "Browser.State",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FileInfo = String; // original interface had only unsupported members
pub const FileInfo_SOURCE: &str = r#"Schema.Struct({
  id: FileID,
  name: short,
  mime: short,
  bytes: count,
  path: Schema.String,
}).annotate({ identifier: "Browser.FileInfo" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type File = String; // original interface had only unsupported members
pub const File_SOURCE: &str = r#"Schema.Struct({
  id: FileID,
  name: short,
  mime: short,
  data: Schema.Uint8ArrayFromBase64.check(Schema.isMaxLength(MAX_FILE_BYTES)),
}).annotate({ identifier: "Browser.File" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ResourceType_SOURCE: &str = r#"Schema.Literals([
  "document",
  "stylesheet",
  "image",
  "media",
  "font",
  "script",
  "xhr",
  "fetch",
  "eventsource",
  "websocket",
  "manifest",
  "other",
]).annotate({ identifier: "Browser.ResourceType" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ResourceType = String /* typeof ResourceType.Type */; // original: type ResourceType = typeof ResourceType.Type
pub const Body_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ state: Schema.Literals(["notRequested", "pending", "empty"]) }),
  Schema.Struct({ state: Schema.Literal("text"), text, truncated: Schema.Boolean }),
  Schema.Struct({
    state: Schema.Literal("unavailable"),
    reason: Schema.Literals(["binary", "notCaptured", "backendUnavailable"]),
  }),
]).annotate({ identifier: "Browser.Body" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Body = String /* typeof Body.Type */; // original: type Body = typeof Body.Type
pub const NetworkRequest_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ ...requestFields, state: Schema.Literal("pending") }),
  Schema.Struct({ ...requestFields, state: Schema.Literal("completed"), durationMs: Schema.Finite }),
  Schema.Struct({ ...requestFields, state: Schema.Literal("failed"), durationMs: Schema.Finite, failure: short }),
]).annotate({ identifier: "Browser.NetworkRequest" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type NetworkRequest = String /* typeof NetworkRequest.Type */; // original: type NetworkRequest = typeof NetworkRequest.Type
pub const ConsoleEntry_SOURCE: &str = r#"Schema.Struct({
  id: short,
  timestampMs: Schema.Finite,
  level,
  text,
  textTruncated: Schema.Boolean,
  source: optional(Schema.Struct({ url: text, line: count, column: count })),
}).annotate({ identifier: "Browser.ConsoleEntry" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ConsoleEntry = String; // original interface had only unsupported members
pub const Waited_SOURCE: &str = r#"Schema.Struct({
  ...Tab.fields,
  met: Schema.Boolean.annotate({ description: "False when the condition did not hold before the timeout." }),
  waited: Schema.Literals(["load", "text", "textGone", "element", "elementGone", "url", "delay"]).annotate({
    description:
      "What the call waited for: the condition it was given or implied"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Waited = String /* typeof Waited.Type */; // original: type Waited = typeof Waited.Type
pub const Operations_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Operation = String /* (typeof Operations)[number] */; // original: type Operation = (typeof Operations)[number]
pub const Shown_SOURCE: &str = r#"Schema.Struct({
  path: short,
  tabID: optional(TabID),
  url: optional(Tab.fields.url),
  tab: optional(Tab),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Action_SOURCE: &str = r#"Schema.Union([...Operations.map((operation) => operation.action), ...fileActions]).annotate({
  identifier: "Browser.Action",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Action = String /* typeof Action.Type */; // original: type Action = typeof Action.Type
pub type Method = String /* Action["type"] */; // original: type Method = Action["type"]
pub type Input = String /* {
  [Name in Operation["name"]]: Schema.Schema.Type<Extract<Operation, { readonly name: Name }>["input"]> & { readonly type: Name }
}[Operation["name"]] */; // original: type Input = {
  [Name in Operation["name"]]: Schema.Schema.Type<Extract<Operation, { readonly name: Name }>["input"]> & { readonly type: Name }
}[Operation["name"]]
pub const Target_SOURCE: &str = r#"Schema.Struct({ resources: Schema.Array(text), key: text })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Target = String /* typeof Target.Type */; // original: type Target = typeof Target.Type
pub const Command_SOURCE: &str = r#"Schema.Struct({
  action: Action,
  generation: optional(count),
  files: Schema.Array(File),
  inspect: optional(Schema.Boolean),
  target: optional(Target),
}).annotate({ identifier: "Browser.Command" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Command = String; // original interface had only unsupported members
pub const Result_SOURCE: &str = r#"Schema.Struct({ value: Schema.Json, files: Schema.Array(File) }).annotate({
  identifier: "Browser.Result",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Result = String; // original interface had only unsupported members
pub const Outcome_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ type: Schema.Literal("success"), result: Result }),
  Schema.Struct({ type: Schema.Literal("failure"), code: short, message: short }),
])
  .pipe(Schema.toTaggedUnion("type"))
  .annotate({ identifier: "Browser.Outcome" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Outcome = String /* typeof Outcome.Type */; // original: type Outcome = typeof Outcome.Type
pub const TunnelTarget_SOURCE: &str = r#"Schema.Struct({
  host: Schema.String.check(Schema.isMinLength(1), Schema.isMaxLength(253), Schema.isPattern(/^[a-zA-Z0-9._:%-]+$/u)),
  port: Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 65_535 })),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TunnelTarget = String /* typeof TunnelTarget.Type */; // original: type TunnelTarget = typeof TunnelTarget.Type
pub const TunnelRead_SOURCE: &str = r#"Schema.Struct({ data: bytes, eof: Schema.Boolean })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TunnelRead = String /* typeof TunnelRead.Type */; // original: type TunnelRead = typeof TunnelRead.Type
pub const TunnelTicket_SOURCE: &str = r#"Schema.Struct({
  ticket: short,
  expiresIn: count,
  protocol: Schema.Literal(1),
  path: Schema.Literal("/api/experimental/browser/tunnel"),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TunnelTicket = String /* typeof TunnelTicket.Type */; // original: type TunnelTicket = typeof TunnelTicket.Type
pub const Control_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({
    type: Schema.Literal("attached"),
    connectionID: Schema.String,
    version: Schema.Literal(4),
    capabilities: optional(Schema.Array(short)),
  }),
  Schema.Struct({
    type: Schema.Literal("command"),
    connectionID: Schema.String,
    requestID: Schema.String,
  }),
  Schema.Struct({ type: Schema.Literal("cancel"), connectionID: Schema.String, requestID: Schema.String }),
])
  .pipe(Schema.toTaggedUnion("type"))
  .annotate({ identifier: "Browser.Control" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Control = String /* typeof Control.Type */; // original: type Control = typeof Control.Type
pub const Definition_SOURCE: &str = r#"Rpc.define({
  id: "experimental.browser",
  methods: {
    attach: {
      input: Schema.Struct({ ...attachment, version: Schema.Literal(4) }),
      output: Schema.Literals(["closed", "replaced"]),
      errors,
    },
    state: { input: Schema.Struct({ ...attachment, state: State }), output: Schema.Void, errors },
    command: { input: Schema.Struct(request), output: Command, errors },
    result: { input: Schema.Struct({ ...request, outcome: Outcome }), output: Schema.Void, errors },
    "tunnel.ticket": {
      input: Schema.Struct({ ...attachment, protocol: Schema.Literal(1) }),
      output: TunnelTicket,
      errors,
    },
    "tunnel.grant": {
      input: Schema.Struct({ ...attachment, target: TunnelTarget, ports: optional(Schema.Array(portNumber)) }),
      output: Schema.Void,
      errors,
    },
    "tunnel.open": { input: Schema.Struct({ ...attachment, target: TunnelTarget }), output: short, errors },
    "tunnel.read": { input: Schema.Struct(tunnel), output: TunnelRead, errors },
    "tunnel.write": {
      input: Schema.Struct({ ...tunnel, data: bytes, end: optional(Schema.Boolean) }),
      output: Schema.Void,
      errors,
    },
    "tunnel.close": { input: Schema.Struct(tunnel), output: Schema.Void, errors },
  },
  events: { control: { schema: Control } },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Codes of the failures the server acts on, beside the general ones (`operation_failed`, `navigation_failed`,
 * `unsupported`). An older desktop sends `operation_failed` for these.
 */
/**
 * Whether a URL or origin belongs to an extension: its pages, frames and the blob: URLs it makes. Such a document runs
 * with the extension's `chrome.*` access, which the agent must never gain.
 */


/** Why the agent may not open `url`, an extension's page. The server and the desktop both refuse with it. */


/**
 * Whether an address without a scheme names this machine (`localhost` and its subdomains, 127.x.x.x, [::1]), which
 * opens over http; any other opens over https.
 */


// A glob such as **/dashboard matches the whole address; plain text matches anywhere in it.


/** What one element probe saw; no count while the page navigated or did not answer. */

const text = Schema.String.check(Schema.isMaxLength(MAX_TEXT))
const short = Schema.String.check(Schema.isMaxLength(2_048))
const count = Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))
// Descriptions go on the inner schema: the model sees the encoded JSON Schema, which `optional` does not annotate.
const limit = optional(
  Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 500 })).annotate({
    description: "Maximum entries, 1–500. Default 100.",
  }),
)
/** The longest wait or pause; longer requests are shortened to it. */
const timeoutMs = optional(Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: MAX_WAIT_MS }))).annotate({
  description: "Timeout in milliseconds, 1–30000. Default 10000.",
})
const waitMs = Schema.Finite.check(Schema.isGreaterThanOrEqualTo(0))
const fileID = Schema.String.check(Schema.isPattern(/^file_[a-f0-9-]{36}$/u))
  .pipe(Schema.brand("Browser.FileID"))
const tab = {
  tabID: TabID.annotate({
    description: "Exact tab ID returned by browser.tabs.open/list. Focus does not select a tool target.",
  }),
}
const frame = {
  frameID: optional(short.annotate({ description: "Frame ID from browser.frames. Omit for the main frame." })),
}
const target = {
  ...tab,
  ref: Ref.annotate({
    description:
      "Element ref from this tab's latest snapshot or a user's browser comment. Never invent or reuse refs across tabs.",
  }),
}
const evaluateRef = optional(
  Ref.annotate({
    description:
      "Element ref from this tab's latest snapshot or a user's browser comment. The script must then be a function; it receives the element and runs in the element's frame, for example (element) => getComputedStyle(element).height. Omit frameID.",
  }),
)
const artifact = {
  ...tab,
  fileID: fileID.annotate({ description: "File ID returned by this tab's capture or download tools." }),
}





const files = { files: Schema.Array(FileInfo) }
const page = { tab: Tab }
const saved = Schema.Struct({ ...page, ...files })
const level = Schema.Literals(["debug", "info", "warning", "error"])
const headers = Schema.Array(Schema.Struct({ name: short, value: text }))
const requestFields = {
  id: short,
  url: text,
  method: short,
  resourceType: ResourceType,
  timestampMs: Schema.Finite,
  statusCode: optional(count),
}

const snapshot = Schema.Struct({ ...page, content: text, truncated: Schema.Boolean })
const snapshotOptions = {
  maxChars: optional(Schema.Int.check(Schema.isBetween({ minimum: 1000, maximum: MAX_TEXT })).annotate({ description: "Maximum output characters, including truncation guidance. Default 20000." })),
  interactive: optional(Schema.Boolean.annotate({ description: "Only actionable refs, with brief context." })),
  maxLines: optional(Schema.Int.check(Schema.isGreaterThanOrEqualTo(1)).annotate({ description: "Maximum returned lines; the character budget still applies." })),
}
const fillText = Schema.String.check(Schema.isMaxLength(10_000))
const bodyOptions = {
  includeBody: optional(Schema.Boolean),
  includeResponseBody: optional(Schema.Boolean),
  maxBodyChars: optional(Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 20_000 }))),
}
const entry = Schema.Struct({ name: short, count, bytes: Schema.Finite })
const node = Schema.Struct({ id: Schema.Finite, name: text, type: short, selfBytes: count, edgeCount: count })
const metrics = Schema.Array(Schema.Struct({ name: short, value: Schema.Finite, unit: short }))
const profiled = Schema.Struct({ ...page, ...files, durationMs: Schema.Finite })
const recording = Schema.Struct({ ...page, recording: Schema.Boolean })
 delay means it paused for elapsedMs.",
  }),
  elapsedMs: count,
  observed: optional(text.annotate({ description: "What the page showed when an unmet wait ended." })),
}).annotate({ identifier: "Browser.Waited" })
/**
 * `fields` are what the desktop receives. `parameters`, when given, are what the model may pass instead, such as
 * aliases the server folds into `fields`.
 */
function operation<
  const Name extends string,
  const Fields extends Schema.Struct.Fields,
  Output extends Schema.Codec<unknown>,
  const Parameters extends Schema.Struct.Fields = Fields,
>(name: Name, description: string, fields: Fields, output: Output, parameters?: Parameters) {
  return {
    name,
    description,
    input: strict(name, (parameters ?? fields) as Parameters),
    output,
    action: Schema.Struct({ type: Schema.Literal(name), ...fields }),
  }
}

// A guessed parameter name fails with the valid ones instead of being dropped. The rest signature leaves the JSON
// Schema open, so input repair keeps the unknown key for this check to name.
function strict<const Fields extends Schema.Struct.Fields>(name: string, fields: Fields) {
  const keys = Object.keys(fields)
  return Schema.StructWithRest(Schema.Struct(fields), [
    Schema.Record(
      Schema.String.check(Schema.makeFilter((key: string) => !keys.includes(key))),
      Schema.Unknown.check(
        Schema.makeFilter(() => `Not a parameter of browser.${name}. Valid parameters: ${keys.join(", ") || "none"}.`),
      ),
    ),
  ])
}

const webAddress = optional(
  short.annotate({
 "#;
