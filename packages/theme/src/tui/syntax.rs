//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/syntax.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SyntaxStyle, type NativeResourceOwner, type RGBA, type ThemeTokenStyle } from "@opentui/core"
//   import type { ResolvedThemeTokens } from "./index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn generateSyntax(_theme: ResolvedThemeTokens, _owner: NativeResourceOwner) {
    // const step = 200
    //   const syntax = theme.syntax
    //   const markdown = theme.markdown
    //   const feedback = theme.text.feedback
    //
    //   const rules = [
    //     rule(["default"], theme.text.base),
    //     rule(["prompt"], theme.hue.accent[step]),
    //     rule(["extmark.file"], feedback.warning.base, { bold: true }),
    //     rule(["extmark.agent"], theme.categorical[0][step], { bold: true }),
    //     rule(["extmark.skill"], (theme.categorical[1] ?? theme.categorical[0])[step], { bold: true }),
    //     rule(
    //       ["extmark.paste"],
    //       // The page color: dark in dark mode, light in light mode. A transparent page (the system theme) falls back to the selected-row text.
    //       theme.background.base.a === 1 ? theme.background.base : theme.text.action.primary.focused,
    //       {
    //         background: feedback.warning.base,
    //         bold: true,
    //       },
    //     ),
    //     rule(["comment", "comment.documentation"], syntax.comment, { italic: true }),
    //     rule(["string", "symbol", "character.special", "character"], syntax.string),
    //     rule(["number", "boolean", "constant", "float"], syntax.number),
    //     rule(["keyword.return", "keyword.conditional", "keyword.repeat", "keyword.coroutine"], syntax.keyword, {
    //       italic: true,
    //     }),
    //     rule(["keyword.type"], syntax.type, { bold: true, italic: true }),
    //     rule(["keyword.function", "function.method"], syntax.function),
    //     rule(["keyword"], syntax.keyword, { italic: true }),
    //     rule(["keyword.import", "string.escape", "string.regexp", "tag.attribute", "keyword.export"], syntax.keyword),
    //     rule(["operator", "keyword.operator", "punctuation.delimiter", "keyword.conditional.ternary"], syntax.operator),
    //     rule(
    //       ["variable", "variable.parameter", "function.method.call", "function.call", "property", "parameter", "field"],
    //       syntax.variable,
    //     ),
    //     rule(["variable.member", "function", "constructor"], syntax.function),
    //     rule(["type", "module", "class", "namespace"], syntax.type),
    //     rule(["type.definition"], syntax.type, { bold: true }),
    //     rule(["punctuation", "punctuation.bracket"], syntax.punctuation),
    //     rule(
    //       ["variable.builtin", "type.builtin", "function.builtin", "module.builtin", "constant.builtin", "variable.super"],
    //       feedback.error.base,
    //     ),
    //     rule(["keyword.directive", "keyword.modifier", "keyword.exception"], syntax.keyword, { italic: true }),
    //     rule(["punctuation.special", "tag.delimiter"], syntax.operator),
    //     rule(
    //       [
    //         "markup.heading",
    //         "markup.heading.2",
    //         "markup.heading.3",
    //         "markup.heading.4",
    //         "markup.heading.5",
    //         "markup.heading.6",
    //       ],
    //       markdown.heading,
    //       { bold: true },
    //     ),
    //     rule(["markup.heading.1"], markdown.heading, { bold: true, underline: true }),
    //     rule(["markup.bold", "markup.strong"], markdown.strong, { bold: true }),
    //     rule(["markup.italic"], markdown.emphasis, { italic: true }),
    // // ... (truncated 26 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function rule(
  scope: string[],
  foreground: RGBA,
  style: Omit<ThemeTokenStyle["style"], "foreground"> = {},
): ThemeTokenStyle {
  return { scope, style: { foreground, ...style } }
}"#;
