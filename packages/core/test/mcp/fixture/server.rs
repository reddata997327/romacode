//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/fixture/server.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { skillEntry, SkillsExtension } from "@modelcontextprotocol/server/ext/skills"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spec {
    pub events: Option<bool>,
    pub resources: Option<String /* false */>,
    pub instructions: Option<String /* false */>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Era {
    Modern,
    Legacy,
}
impl Era {
    pub fn as_str(&self) -> &'static str {
        match self {
            Era::Modern => "modern",
            Era::Legacy => "legacy",
        }
    }
}
pub type StdioSpec = String /* Spec & { readonly era: Era */; // original: type StdioSpec = Spec & { readonly era: Era
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub added: Vec<String>,
    pub tampered: Option<bool>,
}
pub const SKILL: &str = "---\\nname: deploy\\ndescription: Deploy the app\\n---\\n# Deploy\\n\\nRun scripts/run.sh.\\n";
pub const SKILL_FILES_SOURCE: &str = r#"{ "SKILL.md": SKILL, "scripts/run.sh": "echo run" }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const INSTRUCTIONS: &str = "Use the fixture tools.";
pub const README_SOURCE: &str = r#"{ uri: "docs://readme", text: "hello", mimeType: "text/plain" }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const LOGO_SOURCE: &str = r#"{ uri: "docs://logo", blob: "aGVsbG8=", mimeType: "image/png" }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ELICITATION_URL: &str = "https://example.com/authorize";
pub const DISPUTES: &str = "---\\nname: disputes\\ndescription: Handle disputes\\n---\\n# Disputes\\n";
pub fn make(_spec: Spec, _state: State, _changed: String /* () => void */) {
    // const server = new McpServer(
    //     { name: "fixture", title: "Fixture", version: "1.0.0" },
    //     {
    //       ...(spec.instructions === false ? {} : { instructions: INSTRUCTIONS }),
    //       capabilities: {
    //         prompts: {},
    //         ...(spec.events ? { extensions: { "io.modelcontextprotocol/events": {} } } : {}),
    //       },
    //     },
    //   )
    //   server.server.registerCapabilities({ tools: { listChanged: true } })
    //   server.server.setRequestHandler("tools/list", () =>
    //     Promise.resolve({
    //       tools: [
    //         { name: "echo", title: "Echo", inputSchema: { ...object, properties: { text: { type: "string" } } } },
    //         { name: "confirm", inputSchema: object },
    //         { name: "ask", inputSchema: object },
    //         { name: "agree", inputSchema: object },
    //         { name: "roots", inputSchema: object },
    //         { name: "change", inputSchema: object },
    //         { name: "result", inputSchema: object },
    //         {
    //           name: "typed",
    //           inputSchema: object,
    //           outputSchema: { type: "object", properties: { ok: { type: "boolean" } }, required: ["ok"] },
    //         },
    //         ...state.added.map((name) => ({ name, inputSchema: object })),
    //       ],
    //     }),
    //   )
    //   server.server.setRequestHandler("tools/call", (request, ctx) => {
    //     const args = request.params.arguments ?? {}
    //     const responses = ctx.mcpReq.inputResponses
    //     switch (request.params.name) {
    //       case "echo":
    //         return Promise.resolve({
    //           content: typeof args.text === "string" ? [{ type: "text" as const, text: args.text }] : [],
    //           structuredContent: {
    //             args,
    //             sessionID: request.params._meta?.["ai.romacode/sessionID"] ?? null,
    //             progress: request.params._meta?.progressToken !== undefined,
    //           },
    //         })
    //       case "confirm": {
    //         if (!responses)
    //           return Promise.resolve(
    //             inputRequired({
    //               inputRequests: { auth: inputRequired.elicitUrl({ message: "Authorize", url: ELICITATION_URL }) },
    //             }),
    //           )
    //         const response = inputResponse(responses, "auth")
    //         return Promise.resolve({
    //           content: [],
    //           structuredContent: { action: response.kind === "elicit" ? response.action : "cancel" },
    //         })
    //       }
    //       case "ask": {
    //         if (!responses)
    //           return Promise.resolve(
    //             inputRequired({
    // // ... (truncated 111 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The one MCP server every MCP test talks to. It is served in process over Streamable HTTP (both eras), over stdio by
// ./stdio.ts, and over an in-memory transport, so each path is checked against the same surface. It imports only the
// MCP server SDK, so the stdio child starts quickly.



/** The fixture over stdio. `silent` is a legacy server that never answers requests it doesn't know. */
 readonly silent?: boolean }

/** What the server keeps across the instances it creates: modern HTTP builds one per request. */


const object = { type: "object" as const, properties: {} }
const entries = skillEntry("deploy", SKILL_FILES).then((entry) => [entry])
// Not listed, but confirmed by `skills/get`.
const unlisted = skillEntry("billing/disputes", { "SKILL.md": DISPUTES })

/**
 * Tools: `echo` answers with what it received (arguments as structured content, `text` as text, plus the session and
 * whether a progress token came along); `confirm` asks for a URL elicitation; `ask` asks for a form; `agree` for one with no fields;
 * `roots` asks for the client's roots; `change` adds a tool and announces it through `changed`; `result` answers with
 * the result its `result` argument holds; `typed` declares an output schema.
 */


const isResult = (value: unknown): value is CallToolResult =>
  typeof value === "object" && value !== null && "content" in value && Array.isArray(value.content)"#;
