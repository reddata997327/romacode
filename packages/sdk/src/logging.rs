//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/logging.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Formatter, Layer, Logger, References } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}
impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Trace => "trace",
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
            LogLevel::Fatal => "fatal",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogEntry {
    pub level: LogLevel,
    pub message: String,
    pub attributes: Option<String /* Readonly<Record<string, unknown>> */>,
    pub cause: Option<String>,
}
pub type LogWriter = String /* (entry: LogEntry) => void */; // original: type LogWriter = (entry: LogEntry) => void
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogOptions {
    pub level: Option<LogLevel>,
    pub emit: LogWriter,
}
pub fn layer(_log: LogOptions) {
    // const logger = Logger.make((options) => {
    //     if (!log) return
    //     const level = levelNames.get(options.logLevel)
    //     if (!level) return
    //     const entry = Logger.formatStructured.log(options)
    //     const values = Array.isArray(entry.message) ? entry.message : [entry.message]
    //     const [message, ...data] = values
    //     const details =
    //       data.length === 1 && typeof data[0] === "object" && data[0] !== null && !Array.isArray(data[0])
    //         ? (data[0] as Readonly<Record<string, unknown>>)
    //         : undefined
    //     const { cause: detailCause, ...detailAttributes } = details ?? {}
    //     const attributes = {
    //       ...entry.annotations,
    //       ...detailAttributes,
    //       ...(Object.keys(entry.spans).length > 0 ? { spans: entry.spans } : {}),
    //       ...(!details && data.length > 0 ? { data: data.length === 1 ? data[0] : data } : {}),
    //     }
    //     try {
    //       log.emit({
    //         level,
    //         message: typeof message === "string" ? message : Formatter.format(message),
    //         ...(Object.keys(attributes).length > 0 ? { attributes } : {}),
    //         ...(entry.cause === undefined && detailCause === undefined ? {} : { cause: entry.cause ?? detailCause }),
    //       })
    //     } catch {
    //       // A host logger must not break Romacode operations.
    //     }
    //   })
    //   return Layer.merge(
    //     Logger.layer([logger], { mergeWithExisting: false }),
    //     Layer.succeed(References.MinimumLogLevel, levels[log?.level ?? "info"]),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const levels: Record<LogLevel, Logger.Options<unknown>["logLevel"]> = {
  trace: "Trace",
  debug: "Debug",
  info: "Info",
  warn: "Warn",
  error: "Error",
  fatal: "Fatal",
}
const levelNames = new Map<Logger.Options<unknown>["logLevel"], LogLevel>([
  [levels.trace, "trace"],
  [levels.debug, "debug"],
  [levels.info, "info"],
  [levels.warn, "warn"],
  [levels.error, "error"],
  [levels.fatal, "fatal"],
])"#;
