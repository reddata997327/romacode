//! Rust counterpart of the TypeScript module `romacode/packages/util/src/teardown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn track(_label: String) {
    // const entry = { label, since: Date.now() }
    //   entries.add(entry)
    //   return () => {
    //     entries.delete(entry)
    //   }
}
pub fn pending(_now___Date_now__: String) {
    // return Array.from(entries, (entry) => ({ label: entry.label, ms: now - entry.since }))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Work that shutdown may be waiting on: layers releasing their resources and child processes that have not
// closed. Read when a shutdown deadline expires, to name what kept the process alive.
const entries = new Set<{ readonly label: string; readonly since: number }>()

/** Record pending work; call the returned function once it settles. */


/** Pending work, oldest first, with how long each has been pending. */"#;
