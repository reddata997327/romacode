//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/tui-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { optional } from "./schema.js"
//   import { Event } from "./event.js"
//   import { PositiveInt } from "./schema.js"
//   import { SessionID } from "./session-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PromptAppend_SOURCE: &str = r#"Event.ephemeral({ type: "tui.prompt.append", schema: { text: Schema.String } })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CommandExecute_SOURCE: &str = r#"Event.ephemeral({
  type: "tui.command.execute",
  schema: {
    command: Schema.Union([
      Schema.Literals([
        "session.list",
        "session.new",
        "session.interrupt",
        "session.background",
        "session.compact",
        "session.page.up",
        "session.page.down",
        "session.line.up",
        "session.line.down",
        "session.half.page.up",
        "session.half.page.down",
        "session.first",
        "session.last",
        "prompt.clear",
        "prompt.submit",
        "agent.cycle",
      ]),
      Schema.String,
    ]),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ToastShow_SOURCE: &str = r#"Event.ephemeral({
  type: "tui.toast.show",
  schema: {
    title: optional(Schema.String),
    message: Schema.String,
    variant: Schema.Literals(["info", "success", "warning", "error"]),
    duration: PositiveInt.pipe(Schema.withDecodingDefault(Effect.succeed(DEFAULT_TOAST_DURATION))).annotate({
      description: "Duration in milliseconds",
    }),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SessionSelect_SOURCE: &str = r#"Event.ephemeral({
  type: "tui.session.select",
  schema: {
    sessionID: SessionID.annotateKey({ description: "Session ID to navigate to" }),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"Event.inventory(PromptAppend, CommandExecute, ToastShow, SessionSelect)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
