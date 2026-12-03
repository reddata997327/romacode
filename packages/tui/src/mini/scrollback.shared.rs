//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/scrollback.shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SyntaxStyle, TextAttributes, type ColorInput, type NativeResourceOwner } from "@romatui/core"
//   import { type RunEntryTheme, type RunTheme } from "./theme"
//   import type { StreamCommit } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns SyntaxStyle).
pub fn entrySyntax(_theme: RunTheme, _owner: NativeResourceOwner) {
    // return SyntaxStyle.fromStyles(theme.block.syntax?.getAllStyles() ?? {}, owner)
}
// Original TypeScript signature (returns ).
pub fn entryLook(_commit: StreamCommit, _theme: RunEntryTheme) {
    // fg: ColorInput; attrs?: number
}
// Original TypeScript signature (returns ColorInput).
pub fn entryColor(_commit: StreamCommit, _theme: RunTheme) {
    // if (commit.kind === "assistant") {
    //     return theme.entry.assistant.body
    //   }
    //
    //   if (commit.kind === "reasoning") {
    //     return theme.entry.reasoning.body
    //   }
    //
    //   if (entryFailed(commit)) {
    //     return theme.entry.error.body
    //   }
    //
    //   if (commit.kind === "tool") {
    //     return theme.block.text
    //   }
    //
    //   return entryLook(commit, theme.entry).fg
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function entryFailed(commit: StreamCommit): boolean {
  return commit.kind === "tool" && (commit.toolState === "error" || commit.part?.state.status === "error")
}

 {
  if (commit.kind === "user") {
    return {
      fg: theme.user.body,
      //attrs: TextAttributes.BOLD,
    }
  }

  if (entryFailed(commit)) {
    return {
      fg: theme.error.body,
      attrs: TextAttributes.BOLD,
    }
  }

  if (commit.phase === "final") {
    return {
      fg: theme.system.body,
    }
  }

  if (commit.kind === "tool" && commit.phase === "start") {
    return {
      fg: theme.tool.start ?? theme.tool.body,
    }
  }

  if (commit.kind === "assistant") {
    return { fg: theme.assistant.body }
  }

  if (commit.kind === "reasoning") {
    return {
      fg: theme.reasoning.body,
    }
  }

  if (commit.kind === "error") {
    return {
      fg: theme.error.body,
      attrs: TextAttributes.BOLD,
    }
  }

  if (commit.kind === "tool") {
    return { fg: theme.tool.body }
  }

  return { fg: theme.system.body }
}"#;
