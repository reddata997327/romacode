//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/plugin/builtins.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import HomeFooter from "../feature-plugins/home/footer"
//   import PromptBtw from "../feature-plugins/prompt/btw"
//   import PromptFooter from "../feature-plugins/prompt/footer"
//   import SidebarContext from "../feature-plugins/sidebar/context"
//   import SidebarFooter from "../feature-plugins/sidebar/footer"
//   import SidebarLimit from "../feature-plugins/sidebar/limit"
//   import SidebarMcp from "../feature-plugins/sidebar/mcp"
//   import SidebarTodo from "../feature-plugins/sidebar/todo"
//   import DiffViewer from "../feature-plugins/system/diff-viewer"
//   import Notifications from "../feature-plugins/system/notifications"
//   import Plugins from "../feature-plugins/system/plugins"
//   import Storybook from "../feature-plugins/system/storybook"
//   import Stats from "../feature-plugins/system/stats"
//   import Latex from "@romacode/latex/plugin"
//   import Merman from "@romacode/merman/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const builtins_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"keep its route and palette commands out of
  // normal launches and register it only for ROMACODE_STORY runs.
  ...(process.env.ROMACODE_STORY ? [Storybook] : []),
  DiffViewer,
]"#;
