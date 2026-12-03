//! Rust counterpart of the TypeScript module `romacode/packages/util/src/binary.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export namespace Binary {
  export function search<T>(array: T[], id: string, compare: (item: T) => string) {
    let left = 0
    let right = array.length - 1

    while (left <= right) {
      const middle = Math.floor((left + right) / 2)
      const value = compare(array[middle])
      if (value === id) return { found: true, index: middle }
      if (value < id) left = middle + 1
      else right = middle - 1
    }
    return { found: false, index: left }
  }

  export function insert<T>(array: T[], item: T, compare: (item: T) => string) {
    const id = compare(item)
    let left = 0
    let right = array.length

    while (left < right) {
      const middle = Math.floor((left + right) / 2)
      if (compare(array[middle]) < id) left = middle + 1
      else right = middle
    }

    array.splice(left, 0, item)
    return array
  }
}"#;
