//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/endpoint.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns string).
pub fn stateDiagramStartMarkerId(_scope: String) {
    // return scope ? `${scope}.__start` : "__start"
}
// Original TypeScript signature (returns string).
pub fn stateDiagramEndMarkerId(_scope: String) {
    // return scope ? `${scope}.__end` : "__end"
}
// Original TypeScript signature (returns string).
pub fn stateDiagramMarkerId(_position: String /* "from" | "to" */, _scope: String) {
    // return position === "from" ? stateDiagramStartMarkerId(scope) : stateDiagramEndMarkerId(scope)
}
// Original TypeScript signature (returns string).
pub fn normalizeStateDiagramEndpoint(_value: String, _position: String /* "from" | "to" */, _scope: String) {
    // return value === "[*]" ? stateDiagramMarkerId(position, scope) : value
}
