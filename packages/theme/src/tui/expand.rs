//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/expand.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import { ActionState } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Definition).
pub fn expandTheme(_definition: Definition) {
    // return {
    //     ...definition,
    //     ...expandTokens(definition),
    //     ...(definition["@dialog"] ? { "@dialog": expandDialog(definition["@dialog"]) } : {}),
    //   }
}
// Original TypeScript signature (returns ThemeTokensDefinition).
pub fn expandTokens(_definition: ThemeTokensDefinition) {
    // return {
    //     ...definition,
    //     text: expandText(definition.text),
    //     background: expandBackground(definition.background),
    //   }
}
// Original TypeScript signature (returns Record<string, unknown>).
pub fn mergeTheme(____values__unknown__: String) {
    // return values.reduce<Record<string, unknown>>((result, value) => {
    //     if (!isRecord(value)) return result
    //     return Object.entries(value).reduce<Record<string, unknown>>((next, [key, item]) => {
    //       if (item === undefined) return next
    //       return {
    //         ...next,
    //         [key]: isRecord(item) ? mergeTheme(next[key], item) : item,
    //       }
    //     }, result)
    //   }, {})
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function expandDialog(definition: DialogTokensDefinition): DialogTokensDefinition {
  return {
    ...expandTokens(definition),
    ...(definition["@footer"] ? { "@footer": expandTokens(definition["@footer"]) } : {}),
  }
}





function expandText(definition: TextDefinition | undefined): TextDefinition | undefined {
  if (!definition) return
  return {
    ...definition,
    muted: definition.muted ?? (definition.base ? "$text.base" : undefined),
    faint: definition.faint ?? (definition.muted || definition.base ? "$text.muted" : undefined),
    // Selected text reads like the focused row of a list unless the theme picks its own colors.
    selection: definition.selection ?? (definition.base ? "$text.action.primary.$focused" : undefined),
    action: expandActions(definition.action, "text.action"),
    formfield: expandFormfield(definition.formfield, "text.formfield"),
    feedback: definition.feedback
      ? Object.fromEntries(
          Object.entries(definition.feedback).map(([kind, feedback]) => {
            return [
              kind,
              {
                ...feedback,
                muted: feedback.muted ?? (feedback.base ? `$text.feedback.${kind}.base` : undefined),
              },
            ]
          }),
        )
      : undefined,
  }
}

function expandBackground(definition: BackgroundDefinition | undefined): BackgroundDefinition | undefined {
  if (!definition) return
  return {
    ...definition,
    selection: definition.selection ?? (definition.base ? "$background.action.primary.$focused" : undefined),
    action: expandActions(definition.action, "background.action"),
    formfield: expandFormfield(definition.formfield, "background.formfield"),
  }
}

function expandFormfield(definition: StatefulColorDefinition | undefined, path: string) {
  if (!definition?.base) return definition
  return {
    ...definition,
    ...Object.fromEntries(
      ActionState.literals.map((state) => [`$${state}`, definition[`$${state}`] ?? `$${path}.base`]),
    ),
  }
}

function expandActions<Definition extends Partial<Record<string, StatefulColorDefinition>>>(
  definition: Definition | undefined,
  path: string,
) {
  if (!definition) return
  return Object.fromEntries(
    Object.entries(definition).map(([variant, value]) => {
      if (!value?.base) return [variant, value]
      return [
        variant,
        {
          ...value,
          ...Object.fromEntries(
            ActionState.literals.map((state) => [`$${state}`, value[`$${state}`] ?? `$${path}.${variant}.base`]),
          ),
        },
      ]
    }),
  ) as Definition
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}"#;
