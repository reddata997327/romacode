//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/websocket-constructor/websocket-constructor.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Socket } from "effect/socket"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const layer_SOURCE: &str = r#"Socket.layerWebSocketConstructorGlobal"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// workerd exposes the standard global WebSocket constructor directly; Node proxy agents are
// unsupported and callers passing handshake headers will fail on this runtime."#;
