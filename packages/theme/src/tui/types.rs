//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RGBA } from "@opentui/core"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ResolvedActionState = String /* "base" | ActionState */; // original: type ResolvedActionState = "base" | ActionState
pub type ResolvedFormfieldState = ResolvedActionState; // original: type ResolvedFormfieldState = ResolvedActionState
pub type HueScale = String /* Readonly<Record<HueStep, RGBA>> */; // original: type HueScale = Readonly<Record<HueStep, RGBA>>
pub type Hue = String /* Readonly<Record<SemanticHue, HueScale>> */; // original: type Hue = Readonly<Record<SemanticHue, HueScale>>
pub type HueSource = String /* Readonly<{ hue: string */; // original: type HueSource = Readonly<{ hue: string
pub type Categorical = Vec<String /* readonly HueScale */>; // original: type Categorical = readonly HueScale[]
pub type ActionStates = String /* Readonly<Partial<Record<ActionState, boolean>>> */; // original: type ActionStates = Readonly<Partial<Record<ActionState, boolean>>>
pub type StatefulColor = String /* Readonly<Record<ResolvedActionState, RGBA>> & {
  readonly state: (states: ActionStates) => RGBA
} */; // original: type StatefulColor = Readonly<Record<ResolvedActionState, RGBA>> & {
  readonly state: (states: ActionStates) => RGBA
}
pub type FormfieldColor = StatefulColor; // original: type FormfieldColor = StatefulColor
pub type ResolvedThemeTokens = String /* {
  readonly hue: Hue
  readonly categorical: Categorical
  readonly source: (color: RGBA) => HueSource | undefined
  readonly increase: (color: RGBA, amount?: number) => RGBA
  readonly decrease: (color: RGBA, amount?: number) => RGBA
  readonly text: {
    readonly base: RGBA
    readonly muted: RGBA
    readonly faint: RGBA
    /** Text inside a mouse or keyboard text selection. 
    readonly selection: RGBA
    readonly action: Readonly<Record<ActionVariant, StatefulColor>>
    readonly formfield: FormfieldColor
    readonly feedback: Readonly<Record<FeedbackKind, { readonly base: RGBA */; // original: type ResolvedThemeTokens = {
  readonly hue: Hue
  readonly categorical: Categorical
  readonly source: (color: RGBA) => HueSource | undefined
  readonly increase: (color: RGBA, amount?: number) => RGBA
  readonly decrease: (color: RGBA, amount?: number) => RGBA
  readonly text: {
    readonly base: RGBA
    readonly muted: RGBA
    readonly faint: RGBA
    /** Text inside a mouse or keyboard text selection. 
    readonly selection: RGBA
    readonly action: Readonly<Record<ActionVariant, StatefulColor>>
    readonly formfield: FormfieldColor
    readonly feedback: Readonly<Record<FeedbackKind, { readonly base: RGBA
pub type ResolvedTheme = String /* ResolvedThemeTokens & {
  /** The same theme re-resolved on a raised surface. Absolute: every view's surfaces are the base theme's. 
  readonly surface: (name: SurfaceName) => ResolvedTheme
} */; // original: type ResolvedTheme = ResolvedThemeTokens & {
  /** The same theme re-resolved on a raised surface. Absolute: every view's surfaces are the base theme's. 
  readonly surface: (name: SurfaceName) => ResolvedTheme
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"step: HueStep }>
 readonly muted: RGBA }>>
  }
  readonly background: {
    readonly base: RGBA
    /** The highlight behind a mouse or keyboard text selection. */
    readonly selection: RGBA
    readonly raised: {
      readonly base: RGBA
      readonly high: RGBA
      readonly max: RGBA
    }
    readonly action: Readonly<Record<ActionVariant, StatefulColor>>
    readonly formfield: FormfieldColor
    readonly feedback: Readonly<Record<FeedbackKind, { readonly base: RGBA }>>
  }
  readonly border: { readonly base: RGBA }
  readonly scrollbar: { readonly base: RGBA }
  readonly diff: {
    readonly text: {
      readonly added: RGBA
      readonly removed: RGBA
      readonly context: RGBA
      readonly hunkHeader: RGBA
    }
    readonly background: { readonly added: RGBA; readonly removed: RGBA; readonly context: RGBA }
    readonly highlight: { readonly added: RGBA; readonly removed: RGBA }
    readonly lineNumber: {
      readonly text: RGBA
      readonly background: { readonly added: RGBA; readonly removed: RGBA }
    }
  }
  readonly find: {
    readonly text: { readonly current: RGBA }
    readonly background: { readonly match: RGBA; readonly current: RGBA }
  }
  readonly syntax: Readonly<Record<SyntaxToken, RGBA>>
  readonly markdown: Readonly<Record<MarkdownToken, RGBA>>
}"#;
