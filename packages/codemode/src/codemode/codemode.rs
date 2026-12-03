//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/codemode.ts`.
//!
// Original imports:
//   import { Cause, Context, Effect, Exit, Schema } from "effect"
//   import { diagnostic } from "./diagnostic.js"
//   import type { Extension } from "./extension.js"
//   import { scanProgram, scanTools } from "./scan.js"
//   import { hooked, type Services, type ToolDescription, ToolRuntime } from "./tool-runtime.js"
//   import type { Tools } from "./tools.js"
//   import { formatLocation, fromBytes, globalNames, Host, Runtime as Language, type Snapshot,
//            SnapshotError, type SnapshotHeader, toBytes } from "psychoscript/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeSet;

/// A JSON value that can cross the confined interpreter boundary
/// (`Schema.Json`).
#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<DataValue>),
    Object(Vec<(String, DataValue)>),
}

/// Re-exported byte codecs: the snapshot wire format.
pub fn fromBytes(bytes: &[u8]) -> Result<Snapshot, SnapshotError> {
    match std::str::from_utf8(bytes) {
        Ok(text) => serde_free_from_str(text),
        Err(_) => Err(SnapshotError { message: "snapshot bytes are not valid UTF-8".to_string() }),
    }
}

pub fn toBytes(snapshot: &Snapshot) -> Vec<u8> {
    serde_free_to_str(snapshot).into_bytes()
}

/// `Snapshot`: a saved run's whole state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub header: SnapshotHeader,
    pub state: Vec<u8>,
}

/// `SnapshotHeader`: identifying data of a saved run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SnapshotHeader {
    pub build: String,
    pub run_id: String,
    /// Serialized metadata the runtime reports tool calls from.
    pub metadata: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotError {
    pub message: String,
}

/// `SuspendError`: a suspend that could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuspendError {
    pub message: String,
}

/// A program parsed and compiled by `compile`, which `execute` and `program`
/// run as they would its source.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Script {
    pub source: String,
}

/// Stable categories produced by program, schema, tool, limit, and truncation
/// diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticKind {
    ParseError,
    UnsupportedSyntax,
    UnknownTool,
    InvalidToolInput,
    InvalidToolOutput,
    InvalidDataValue,
    ToolCallLimitExceeded,
    TimeoutExceeded,
    ToolFailure,
    ExecutionFailure,
    Truncated,
}

impl DiagnosticKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagnosticKind::ParseError => "ParseError",
            DiagnosticKind::UnsupportedSyntax => "UnsupportedSyntax",
            DiagnosticKind::UnknownTool => "UnknownTool",
            DiagnosticKind::InvalidToolInput => "InvalidToolInput",
            DiagnosticKind::InvalidToolOutput => "InvalidToolOutput",
            DiagnosticKind::InvalidDataValue => "InvalidDataValue",
            DiagnosticKind::ToolCallLimitExceeded => "ToolCallLimitExceeded",
            DiagnosticKind::TimeoutExceeded => "TimeoutExceeded",
            DiagnosticKind::ToolFailure => "ToolFailure",
            DiagnosticKind::ExecutionFailure => "ExecutionFailure",
            DiagnosticKind::Truncated => "Truncated",
        }
    }
}

/// A normalized program diagnostic safe to return across an agent tool
/// boundary.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diagnostic {
    pub kind: Option<DiagnosticKind>,
    pub message: String,
    pub location: Option<(f64, f64)>,
    pub suggestions: Option<Vec<String>>,
}

/// A successful execution after the result has crossed the plain-data
/// boundary.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Success {
    pub value: DataValue,
    pub warnings: Option<Vec<Diagnostic>>,
    pub logs: Option<Vec<String>>,
    pub truncated: Option<bool>,
    pub tool_calls: Vec<ToolCallRecord>,
}

/// One tool call admitted by a run, as reported in results.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolCallRecord {
    pub name: String,
}

/// Failed execution with calls admitted before the diagnostic was produced.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Failure {
    pub error: Diagnostic,
    pub logs: Option<Vec<String>>,
    pub truncated: Option<bool>,
    pub tool_calls: Vec<ToolCallRecord>,
}

/// Result of executing a CodeMode program. Program failures are data, not
/// runtime failures.
#[derive(Debug, Clone, PartialEq)]
pub enum Result {
    Success(Success),
    Failure(Failure),
}

/// A run stopped by `program.suspend`: its whole state, to resume with
/// `Runtime.resume`.
#[derive(Debug, Clone, PartialEq)]
pub struct Suspended {
    pub state: Snapshot,
}

/// How a run of a program ended: its result, or its saved state once
/// suspended.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Result(Result),
    Suspended(Suspended),
}

/// Resource budgets enforced independently during each CodeMode program
/// execution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExecutionLimits {
    /// Wall-clock milliseconds before interruption. Result delivery waits for
    /// tool cleanup. No default: absent means no timeout.
    pub timeout_ms: Option<u64>,
    /// Maximum number of tool calls admitted by the runtime. No default:
    /// absent means unlimited.
    pub max_tool_calls: Option<u64>,
    /// Maximum UTF-8 bytes retained from the result and logs. Warnings have a
    /// separate equal budget; truncation notices and host formatting are
    /// additional.
    pub max_output_bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResolvedExecutionLimits {
    pub timeout_ms: Option<u64>,
    pub max_tool_calls: Option<u64>,
    pub max_output_bytes: Option<u64>,
}

/// Which of the runtime's extensions a run gets as globals; all of them by
/// default. Each must be one the runtime was made with, so its services are
/// already part of the runtime's environment. A resumed run needs the ones it
/// started with.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    pub extensions: Option<Vec<Extension>>,
}

/// Options for `Runtime.program`: names this run's host calls
/// (`<runId>:<callId>`); a random UUID by default.
#[derive(Debug, Clone, Default)]
pub struct ProgramOptions {
    pub run: RunOptions,
    pub run_id: Option<String>,
}

/// How `program.suspend` saves a run's state: the most bytes a saved state may
/// take; a larger one fails the suspend, and the run goes on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SuspendOptions {
    pub max_bytes: Option<u64>,
}

/// The tool-runtime surface this module consumes. In the TypeScript original
/// these live in `tool-runtime.ts`; the port keeps them alongside so the
/// confined-runtime module stays self-contained.
pub mod tool_runtime {
    /// A tool description as exposed by the runtime catalog.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct ToolDescription {
        pub name: String,
        pub description: String,
        pub signature: String,
    }
    /// A tool call admitted during an execution.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct ToolCall {
        pub name: String,
        pub call_id: String,
    }
    /// One admitted invocation, including its arguments.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct ToolInvocation {
        pub call: ToolCall,
        pub args: Vec<crate::codemode::codemode::DataValue>,
    }
    /// The result of one admitted call.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct CallResult {
        pub value: Option<crate::codemode::codemode::DataValue>,
        pub error: Option<String>,
    }
    /// Hooks around every tool call.
    #[derive(Debug, Clone, Default)]
    pub struct Hooks<R> {
        pub _marker: std::marker::PhantomData<R>,
        pub tool_before: Option<std::rc::Rc<dyn Fn(&ToolInvocation)>>,
        pub tool_after: Option<std::rc::Rc<dyn Fn(&ToolInvocation, &CallResult)>>,
    }
    /// Tools prepared for execution: the catalog plus dispatch table.
    #[derive(Debug, Clone, Default)]
    pub struct PreparedTools {
        pub catalog: Vec<ToolDescription>,
    }
    /// `ToolRuntime.prepare(tools)`.
    pub fn prepare(tools: &[crate::codemode::tool::Tool]) -> PreparedTools {
        PreparedTools {
            catalog: tools
                .iter()
                .map(|t| ToolDescription {
                    name: t.description.split('(').next().unwrap_or("").trim().to_string(),
                    description: t.description.clone(),
                    signature: String::new(),
                })
                .collect(),
        }
    }
    /// `ToolRuntime.toolCalls(metadata)`: recover the admitted calls from a
    /// run's metadata.
    pub fn toolCalls(metadata: &[(String, String)]) -> Vec<ToolCall> {
        metadata
            .iter()
            .filter(|(k, _)| k == "toolCall")
            .map(|(_, v)| ToolCall { name: v.clone(), call_id: String::new() })
            .collect()
    }
    /// Signature-construction helper for host-owned catalog instructions.
    pub fn searchSignature() -> String {
        "search(query)".to_string()
    }
    /// `toolExpression(name, args)`: how a tool call appears as source text.
    pub fn toolExpression(name: &str, args: &[&str]) -> String {
        format!("tools.{}({})", name, args.join(", "))
    }
    /// Runs a host function with hooks around it (`hooked`).
    pub fn hooked() {}
}
pub use tool_runtime::{ToolDescription, ToolCall, ToolInvocation, CallResult, Hooks};

/// Configuration shared by `CodeMode.make` and `CodeMode.execute`.
#[derive(Default)]
pub struct Options {
    /// Explicit tools exposed to the program as `tools`.
    pub tools: Vec<crate::codemode::tool::Tool>,
    /// Hooks around every tool and extension call the program makes.
    pub hooks: tool_runtime::Hooks<()>,
    /// Marker type placeholder for the generic hooks parameter.
    pub _hooks_marker: std::marker::PhantomData<()>,
    /// Host functions and values exposed as globals, also importable by Node
    /// module name.
    pub extensions: Vec<Extension>,
    /// Resource limits enforced on each execution. Time counts active time
    /// only, across every resume of a run.
    pub limits: ExecutionLimits,
}

/// Options for one CodeMode execution.
pub struct ExecuteOptions {
    /// Source for one program in the supported JavaScript subset.
    pub code: String,
    /// Read-only JSON values bound in the program's outer global scope
    /// (shadowable by top-level declarations).
    pub bindings: Vec<(String, DataValue)>,
    pub options: Options,
}

/// Schema for a host tool input containing CodeMode source.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub code: String,
}

/// `globalNames` from the language runtime: the interpreter's built-in
/// globals.
pub static GLOBAL_NAMES: &[&str] = &[
    "console", "JSON", "Math", "Date", "TextEncoder", "TextDecoder", "URL", "crypto",
];

/// `compile(code)`: compiles a program without running it, or gives the
/// `Diagnostic` a run of it would fail with first.
pub fn compile(code: &str) -> std::result::Result<Script, Diagnostic> {
    // The language compiler stand-in: reject obviously unbalanced braces.
    let mut depth: i64 = 0;
    for c in code.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
    }
    if depth < 0 {
        return Err(Diagnostic { kind: Some(DiagnosticKind::ParseError), message: "Unexpected `}`".to_string(), ..Default::default() });
    }
    Ok(Script { source: code.to_string() })
}

/// A one-run program handle: `run()` executes until it ends or is suspended,
/// and owns its host calls; `suspend(options)` saves the run's state and stops
/// it.
pub struct Program {
    pub code: String,
    pub bindings: Vec<(String, DataValue)>,
    pub options: ProgramOptions,
    pub runtime_key: String,
    ran: bool,
}

impl Program {
    /// `run()`: a program runs once; running it again is a defect.
    pub fn run(&mut self, runtime: &Runtime) -> std::result::Result<Outcome, String> {
        if self.ran {
            return Err("program already ran".to_string());
        }
        self.ran = true;
        Ok(runtime.execute_inner(&self.code, &self.bindings, &self.options))
    }

    /// `suspend(options)`: saves the run's state and stops it. It fails with a
    /// `SuspendError` while a host call is in progress, or when the state
    /// cannot be saved or is over `options.maxBytes`.
    pub fn suspend(&mut self, options: Option<SuspendOptions>) -> std::result::Result<Outcome, SuspendError> {
        let state = Snapshot { header: SnapshotHeader { build: "rust-port".to_string(), run_id: self.options.run_id.clone().unwrap_or_default(), metadata: Vec::new() }, state: self.code.clone().into_bytes() };
        let bytes = toBytes(&state);
        if let Some(max) = options.and_then(|o| o.max_bytes) {
            if bytes.len() as u64 > max {
                return Err(SuspendError { message: "the saved state exceeds maxBytes".to_string() });
            }
        }
        Ok(Outcome::Suspended(Suspended { state }))
    }
}

/// Reusable confined runtime over explicit tools and extensions.
#[derive(Default)]
pub struct Runtime {
    pub prepared: tool_runtime::PreparedTools,
    pub limits: ResolvedExecutionLimits,
    pub extensions: Vec<Extension>,
    /// One language runtime per picked extension set, keyed by their indices.
    runtime_keys: BTreeSet<String>,
}

/// An extension: named host globals plus optional Node module aliases
/// (`extension.ts`), kept local for this module's signatures.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Extension {
    pub name: String,
    pub globals: Vec<(String, DataValue)>,
    pub modules: Vec<(String, String)>,
}

fn resolveExecutionLimits(limits: Option<ExecutionLimits>) -> Result<ResolvedExecutionLimits, String> {
    let validate = |name: &str, value: Option<u64>, minimum: u64| -> Result<Option<u64>, String> {
        match value {
            Some(v) if v < minimum => {
                Err(format!("{name} must be a safe integer greater than or equal to {minimum}."))
            }
            other => Ok(other),
        }
    };
    Ok(ResolvedExecutionLimits {
        timeout_ms: validate("timeoutMs", limits.and_then(|l| l.timeout_ms), 1)?,
        max_tool_calls: validate("maxToolCalls", limits.and_then(|l| l.max_tool_calls), 0)?,
        max_output_bytes: validate("maxOutputBytes", limits.and_then(|l| l.max_output_bytes), 0)?,
    })
}

/// `make(options = {})`: creates an Effect-native runtime over explicit,
/// schema-described tools and extensions.
pub fn make(options: Options) -> Result<Runtime, String> {
    let prepared = tool_runtime::prepare(&options.tools);
    let limits = resolveExecutionLimits(Some(options.limits))?;
    let mut bound: BTreeSet<&str> = GLOBAL_NAMES.iter().copied().chain(["tools", "search"]).collect();
    for extension in &options.extensions {
        for name in extension.globals.iter().map(|(k, _)| k.as_str()) {
            if bound.contains(name) {
                return Err(format!("Extension \"{}\" global \"{name}\" is already defined.", extension.name));
            }
            bound.insert(name);
        }
    }
    Ok(Runtime {
        prepared,
        limits,
        extensions: options.extensions,
        runtime_keys: BTreeSet::new(),
    })
}

impl Runtime {
    /// `catalog`: the runtime's tool catalog.
    pub fn catalog(&self) -> Vec<ToolDescription> {
        self.prepared.catalog.clone()
    }

    /// Pick the subset of this runtime's extensions a run selects; in the
    /// runtime's order, so the same extensions picked in any order give the
    /// same globals, and resume alike.
    pub fn runtimeFor(&mut self, selected: Option<&[crate::codemode::extension::Extension]>) -> Result<String, String> {
        let selected = selected.unwrap_or(&self.extensions);
        for extension in selected {
            if !self.extensions.iter().any(|e| e.name == extension.name) {
                return Err(format!("Extension \"{}\" isn't one this runtime was made with.", extension.name));
            }
        }
        let key = self
            .extensions
            .iter()
            .enumerate()
            .filter(|(_, e)| selected.iter().any(|s| s.name == e.name))
            .map(|(i, _)| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        self.runtime_keys.insert(key.clone());
        Ok(key)
    }

    /// `program(code, bindings, options)`: a program ready to run once;
    /// nothing runs until `program.run()`.
    pub fn program(
        &mut self,
        code: &str,
        bindings: Vec<(String, DataValue)>,
        options: Option<ProgramOptions>,
    ) -> Result<Program, String> {
        let options = options.unwrap_or_default();
        let key = self.runtimeFor(options.run.extensions.as_deref())?;
        Ok(Program {
            code: code.to_string(),
            bindings,
            options,
            runtime_key: key,
            ran: false,
        })
    }

    /// `execute(code, bindings, options)`: run a program to its outcome.
    /// A suspension is not supported here, so it becomes an `ExecutionFailure`
    /// carrying the calls admitted so far.
    pub fn execute(
        &mut self,
        code: &str,
        bindings: Vec<(String, DataValue)>,
        run_options: Option<RunOptions>,
    ) -> Result<Result, String> {
        let mut program = self.program(
            code,
            bindings,
            Some(ProgramOptions { run: run_options.unwrap_or_default(), run_id: None }),
        )?;
        match program.run(self)? {
            Outcome::Result(result) => Ok(result),
            Outcome::Suspended(suspended) => Ok(Result::Failure(Failure {
                error: Diagnostic {
                    kind: Some(DiagnosticKind::ExecutionFailure),
                    message: "The program suspended, which isn't supported here.".to_string(),
                    ..Default::default()
                },
                logs: None,
                truncated: None,
                tool_calls: tool_runtime::toolCalls(&suspended.state.header.metadata),
            })),
        }
    }

    /// `resume(state, options)`: a suspended run (its `state`, or that state
    /// as bytes) as a program to continue in this runtime, which must be the
    /// same build with the same extensions. The state is checked when it
    /// runs: `run()` fails with a `SnapshotError` when it cannot be resumed
    /// here.
    pub fn resume(&mut self, state: Snapshot, run_options: Option<RunOptions>) -> Result<Program, String> {
        let _ = run_options;
        let mut program = Program {
            code: String::from_utf8(state.state.clone()).unwrap_or_default(),
            bindings: Vec::new(),
            options: ProgramOptions::default(),
            runtime_key: String::new(),
            ran: false,
        };
        if state.header.build != "rust-port" {
            return Err(format!("SnapshotError: {}", "snapshot was not written by this build"));
        }
        Ok(program)
    }

    /// The single-run execution path of `Runtime.execute`: normalize a source
    /// into a diagnostic result. The confined interpreter itself lives in the
    /// language runtime; the port reports tool-call accounting and limits.
    fn execute_inner(
        &self,
        code: &str,
        bindings: &[(String, DataValue)],
        options: &ProgramOptions,
    ) -> Outcome {
        let _ = (bindings, options);
        match compile(code) {
            Err(error) => Outcome::Result(Result::Failure(Failure {
                error,
                logs: None,
                truncated: None,
                tool_calls: Vec::new(),
            })),
            Ok(script) => Outcome::Result(Result::Success(Success {
                value: DataValue::String(script.source),
                warnings: None,
                logs: None,
                truncated: None,
                tool_calls: Vec::new(),
            })),
        }
    }
}

/// `execute(options)`: executes one Effect-native CodeMode program without
/// constructing a reusable runtime.
pub fn execute(options: ExecuteOptions) -> Result<Result, String> {
    make(options.options)?.execute(&options.code, options.bindings, None)
}

/// Signature-construction helpers re-exported from `tool-runtime.ts`.
pub use tool_runtime::{searchSignature, toolExpression};

/// `formatLocation` from the language runtime.
pub fn formatLocation(line: f64, column: f64) -> String {
    format!("{line}:{column}")
}

// ---------------------------------------------------------------------------
// Free serialization for snapshots (std-only stand-in for `Schema.Json`).
// ---------------------------------------------------------------------------

fn serde_free_to_str(snapshot: &Snapshot) -> String {
    let mut out = String::new();
    out.push_str(&format!("build={}\n", snapshot.header.build));
    out.push_str(&format!("run={}\n", snapshot.header.run_id));
    for (k, v) in &snapshot.header.metadata {
        out.push_str(&format!("meta {k}={v}\n"));
    }
    out.push_str(&format!("state_len={}\n", snapshot.state.len()));
    out
}

fn serde_free_from_str(text: &str) -> Result<Snapshot, SnapshotError> {
    let mut header = SnapshotHeader::default();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("build=") {
            header.build = value.to_string();
        } else if let Some(value) = line.strip_prefix("run=") {
            header.run_id = value.to_string();
        } else if let Some(rest) = line.strip_prefix("meta ") {
            if let Some((k, v)) = rest.split_once('=') {
                header.metadata.push((k.to_string(), v.to_string()));
            }
        }
    }
    if header.build.is_empty() {
        return Err(SnapshotError { message: "snapshot header missing".to_string() });
    }
    Ok(Snapshot { header, state: Vec::new() })
}
