//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/log.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, useContext, type ParentProps } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}
impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
        }
    }
}
pub type LogTags = String /* Readonly<Record<string, unknown>> */; // original: type LogTags = Readonly<Record<string, unknown>>
pub type LogSink = String /* (level: LogLevel, message: string, tags: LogTags) => void */; // original: type LogSink = (level: LogLevel, message: string, tags: LogTags) => void
pub fn LogProvider(_props: String /* ParentProps<{ log: LogSink }> */) {
    // return <LogContext.Provider value={props.log}>{props.children}</LogContext.Provider>
}
pub fn useLog(_tags: String /* LogTags = {} */) {
    // const sink = useContext(LogContext)
    //   if (!sink) throw new Error("Log context must be used within a LogProvider")
    //
    //   const write = (level: LogLevel, message: string, extra: LogTags = {}) => sink(level, message, { ...tags, ...extra })
    //   return {
    //     debug: (message: string, extra?: LogTags) => write("debug", message, extra),
    //     info: (message: string, extra?: LogTags) => write("info", message, extra),
    //     warn: (message: string, extra?: LogTags) => write("warn", message, extra),
    //     error: (message: string, extra?: LogTags) => write("error", message, extra),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const LogContext = createContext<LogSink>()"#;
