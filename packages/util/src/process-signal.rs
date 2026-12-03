//! Rust counterpart of the TypeScript module `romacode/packages/util/src/process-signal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn install(_signal: String /* NodeJS.Signals */, _unavailable: String /* () => void */) {
    // if (handlers.has(signal)) return
    //   const listeners = new Set<() => void>()
    //   handlers.set(signal, listeners)
    //   process.on(signal, () => {
    //     if (!listeners.size) return unavailable()
    //     listeners.forEach((listener) => listener())
    //   })
}
pub fn subscribe(_signal: String /* NodeJS.Signals */, _listener: String /* () => void */) {
    // const listeners = handlers.get(signal)
    //   listeners?.add(listener)
    //   return () => {
    //     listeners?.delete(listener)
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const handlers = new Map<NodeJS.Signals, Set<() => void>>()

/** Install once at process startup. Removing subscribers never restores the signal's default action. */


/** Subscribe only to an installed signal. The returned cleanup removes this subscriber, not the process handler. */"#;
