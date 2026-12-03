//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/cli/diff.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn diffRecords(_left: String /* Record<string */, _unknown_: String, _right: String /* Record<string */, _unknown_: String, _sides: Vec<String /* readonly string */>) {
    // const keys = [...new Set([...Object.keys(left), ...Object.keys(right)])]
    //   return keys
    //     .flatMap((key) => {
    //       const a = lines(left[key])
    //       const b = lines(right[key])
    //       if (a.join("\n") === b.join("\n")) return []
    //       const width = Math.max(a.length, b.length)
    //       const rows = Array.from({ length: width }, (_, index) => {
    //         const same = a[index] === b[index]
    //         return [
    //           `  ${same ? " " : "-"} ${sides[0]} | ${a[index] ?? "<none>"}`,
    //           ...(same ? [] : [`  + ${sides[1]} | ${b[index] ?? "<none>"}`]),
    //         ]
    //       })
    //       return [`${key}:`, ...rows.flat()]
    //     })
    //     .join("\n")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A readable report of how two P-CLI or P-PTY records differ: one block per differing field, with
// the lines of each side marked where they differ. An empty string means equal.



function lines(value: unknown) {
  if (value === undefined) return []
  if (typeof value === "string") return value.split("\n")
  return JSON.stringify(value, null, 2).split("\n")
}"#;
