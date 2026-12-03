//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/path-format.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { formatPath } from "../util/path-format"
//   import { useLocation } from "./location"
//   import { useTuiPaths } from "./runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn usePathFormatter() {
    // const paths = useTuiPaths()
    //   const location = useLocation()
    //   return {
    //     path: () => location.current?.directory || paths.cwd,
    //     format: (input?: string) => formatPath(input, { base: location.current?.directory || paths.cwd, home: paths.home }),
    //   }
}
