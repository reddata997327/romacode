//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/schema.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const HueStep_SOURCE: &str = r#"Schema.Literals([100, 200, 300, 400, 500, 600, 700, 800, 900])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type HueStep = String /* Schema.Schema.Type<typeof HueStep> */; // original: type HueStep = Schema.Schema.Type<typeof HueStep>
#[derive(Debug, Clone, PartialEq)]
pub enum SemanticHue {
    Accent,
    Interactive,
    Neutral,
}
impl SemanticHue {
    pub fn as_str(&self) -> &'static str {
        match self {
            SemanticHue::Accent => "accent",
            SemanticHue::Interactive => "interactive",
            SemanticHue::Neutral => "neutral",
        }
    }
}
pub const ActionVariant_SOURCE: &str = r#"Schema.Literals(["primary", "secondary", "destructive"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ActionVariant = String /* Schema.Schema.Type<typeof ActionVariant> */; // original: type ActionVariant = Schema.Schema.Type<typeof ActionVariant>
pub const ActionState_SOURCE: &str = r#"Schema.Literals(["disabled", "pressed", "focused", "selected", "hovered"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ActionState = String /* Schema.Schema.Type<typeof ActionState> */; // original: type ActionState = Schema.Schema.Type<typeof ActionState>
pub type ActionStateKey = String /* `$${ActionState}` */; // original: type ActionStateKey = `$${ActionState}`
pub const SurfaceName_SOURCE: &str = r#"Schema.Literals(["dialog", "dialog.footer"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SurfaceName = String /* Schema.Schema.Type<typeof SurfaceName> */; // original: type SurfaceName = Schema.Schema.Type<typeof SurfaceName>
pub const FormfieldState_SOURCE: &str = r#"ActionState"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FormfieldState = ActionState; // original: type FormfieldState = ActionState
pub type FormfieldStateKey = String /* `$${FormfieldState}` */; // original: type FormfieldStateKey = `$${FormfieldState}`
pub const FeedbackKind_SOURCE: &str = r#"Schema.Literals(["error", "warning", "success", "info"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FeedbackKind = String /* Schema.Schema.Type<typeof FeedbackKind> */; // original: type FeedbackKind = Schema.Schema.Type<typeof FeedbackKind>
pub type Mode = String /* Schema.Schema.Type<typeof Mode> */; // original: type Mode = Schema.Schema.Type<typeof Mode>
pub const HueName_SOURCE: &str = r#"Schema.NonEmptyString"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type HueName = String /* Schema.Schema.Type<typeof HueName> */; // original: type HueName = Schema.Schema.Type<typeof HueName>
pub const CategoricalDefinition_SOURCE: &str = r#"Schema.Array(HueName).check(Schema.isMinLength(1))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CategoricalDefinition = String /* Schema.Schema.Type<typeof CategoricalDefinition> */; // original: type CategoricalDefinition = Schema.Schema.Type<typeof CategoricalDefinition>
pub type HueDefinition = String /* Schema.Schema.Type<typeof HueDefinition> &
  Readonly<Record<SemanticHue, HueValueDefinition>> */; // original: type HueDefinition = Schema.Schema.Type<typeof HueDefinition> &
  Readonly<Record<SemanticHue, HueValueDefinition>>
pub type StatefulColorDefinition = String /* Schema.Schema.Type<typeof StatefulColorDefinition> */; // original: type StatefulColorDefinition = Schema.Schema.Type<typeof StatefulColorDefinition>
pub type FormfieldColorDefinition = StatefulColorDefinition; // original: type FormfieldColorDefinition = StatefulColorDefinition
pub type TextDefinition = String /* Schema.Schema.Type<typeof TextDefinition> */; // original: type TextDefinition = Schema.Schema.Type<typeof TextDefinition>
pub type BackgroundDefinition = String /* Schema.Schema.Type<typeof BackgroundDefinition> */; // original: type BackgroundDefinition = Schema.Schema.Type<typeof BackgroundDefinition>
pub const SyntaxToken_SOURCE: &str = r#"Schema.Literals([
  "comment",
  "keyword",
  "function",
  "variable",
  "string",
  "number",
  "type",
  "operator",
  "punctuation",
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SyntaxToken = String /* Schema.Schema.Type<typeof SyntaxToken> */; // original: type SyntaxToken = Schema.Schema.Type<typeof SyntaxToken>
pub const SyntaxDefinition_SOURCE: &str = r#"Schema.Record(SyntaxToken, Schema.optionalKey(HueColorValue))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SyntaxDefinition = String /* Schema.Schema.Type<typeof SyntaxDefinition> */; // original: type SyntaxDefinition = Schema.Schema.Type<typeof SyntaxDefinition>
pub const MarkdownToken_SOURCE: &str = r#"Schema.Literals([
  "text",
  "heading",
  "link",
  "linkText",
  "code",
  "blockQuote",
  "emphasis",
  "strong",
  "horizontalRule",
  "listItem",
  "listEnumeration",
  "image",
  "imageText",
  "codeBlock",
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MarkdownToken = String /* Schema.Schema.Type<typeof MarkdownToken> */; // original: type MarkdownToken = Schema.Schema.Type<typeof MarkdownToken>
pub const MarkdownDefinition_SOURCE: &str = r#"Schema.Record(MarkdownToken, Schema.optionalKey(HueColorValue))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MarkdownDefinition = String /* Schema.Schema.Type<typeof MarkdownDefinition> */; // original: type MarkdownDefinition = Schema.Schema.Type<typeof MarkdownDefinition>
pub type DiffDefinition = String /* Schema.Schema.Type<typeof DiffDefinition> */; // original: type DiffDefinition = Schema.Schema.Type<typeof DiffDefinition>
pub type FindDefinition = String /* Schema.Schema.Type<typeof FindDefinition> */; // original: type FindDefinition = Schema.Schema.Type<typeof FindDefinition>
pub type ThemeTokensDefinition = String /* Schema.Schema.Type<typeof ThemeTokensDefinition> */; // original: type ThemeTokensDefinition = Schema.Schema.Type<typeof ThemeTokensDefinition>
pub type DialogTokensDefinition = String /* Schema.Schema.Type<typeof DialogTokensDefinition> */; // original: type DialogTokensDefinition = Schema.Schema.Type<typeof DialogTokensDefinition>
pub const ThemeDefinition_SOURCE: &str = r#"ThemeDefinitionFields"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ThemeDefinition = String /* Schema.Schema.Type<typeof ThemeDefinition> */; // original: type ThemeDefinition = Schema.Schema.Type<typeof ThemeDefinition>
pub const BaseThemeDefinition_SOURCE: &str = r#"Schema.Struct({
  categorical: CategoricalDefinition,
  ...CompleteThemeTokensDefinition.fields,
  "@dialog": Schema.optional(DialogTokensDefinition),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type BaseThemeDefinition = String /* Schema.Schema.Type<typeof BaseThemeDefinition> */; // original: type BaseThemeDefinition = Schema.Schema.Type<typeof BaseThemeDefinition>
pub const ModeDefinition_SOURCE: &str = r#"Schema.Struct({
  hue: HueDefinition,
  categorical: Schema.optional(CategoricalDefinition),
  ...ThemeTokensDefinition.fields,
  "@dialog": Schema.optional(DialogTokensDefinition),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ModeDefinition = String /* Schema.Schema.Type<typeof ModeDefinition> */; // original: type ModeDefinition = Schema.Schema.Type<typeof ModeDefinition>
pub const ThemeDocument_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({
    ...FileMetadata,
    base: BaseThemeDefinition,
    light: ModeDefinition,
    dark: Schema.optional(ModeDefinition),
  }),
  Schema.Struct({
    ...FileMetadata,
    base: BaseThemeDefinition,
    light: Schema.optional(ModeDefinition),
    dark: ModeDefinition,
  }),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ThemeDocument = String /* Schema.Schema.Type<typeof ThemeDocument> */; // original: type ThemeDocument = Schema.Schema.Type<typeof ThemeDocument>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Mode = Schema.Literals(["light", "dark"])
const HexColor = Schema.String.check(Schema.isPattern(/^#(?:[\da-f]{3}|[\da-f]{4}|[\da-f]{6}|[\da-f]{8})$/i))

const ColorValue = Schema.Union([
  HexColor,
  Schema.Literal("transparent"),
  Schema.TemplateLiteral(["$", Schema.NonEmptyString]),
])

const HueColorValue = Schema.Union([
  HexColor,
  Schema.String.check(Schema.isPattern(/^\$hue\..+\.(?:100|200|300|400|500|600|700|800|900)$/)),
])

const HueScaleDefinition = Schema.Record(HueStep, HexColor)
const HueValueDefinition = Schema.Union([
  Schema.String.check(Schema.isPattern(/^\$hue\..+$/)),
  HueScaleDefinition,
])
type HueValueDefinition = Schema.Schema.Type<typeof HueValueDefinition>
const HueRecord = Schema.Record(HueName, HueValueDefinition)
const HueDefinition = HueRecord.check(
  Schema.makeFilter<Schema.Schema.Type<typeof HueRecord>>((hues) => {
    const missing = (["accent", "interactive", "neutral"] satisfies readonly SemanticHue[]).filter(
      (name) => hues[name] === undefined,
    )
    return missing.length ? `Missing required semantic hues: ${missing.join(", ")}` : undefined
  }),
)
const StatefulColorDefinition = Schema.Struct({
  base: Schema.optional(ColorValue),
  $hovered: Schema.optional(ColorValue),
  $focused: Schema.optional(ColorValue),
  $pressed: Schema.optional(ColorValue),
  $selected: Schema.optional(ColorValue),
  $disabled: Schema.optional(ColorValue),
})
const ActionColorDefinition = Schema.Struct({
  primary: Schema.optional(StatefulColorDefinition),
  secondary: Schema.optional(StatefulColorDefinition),
  destructive: Schema.optional(StatefulColorDefinition),
})

const TextFeedbackDefinition = Schema.Struct({
  base: Schema.optional(ColorValue),
  muted: Schema.optional(ColorValue),
})

const BackgroundFeedbackDefinition = Schema.Struct({
  base: Schema.optional(ColorValue),
})

const TextDefinition = Schema.Struct({
  base: Schema.optional(ColorValue),
  muted: Schema.optional(ColorValue),
  faint: Schema.optional(ColorValue),
  selection: Schema.optional(ColorValue),
  action: Schema.optional(ActionColorDefinition),
  formfield: Schema.optional(StatefulColorDefinition),
  feedback: Schema.optional(
    Schema.Struct({
      error: Schema.optional(TextFeedbackDefinition),
      warning: Schema.optional(TextFeedbackDefinition),
      success: Schema.optional(TextFeedbackDefinition),
      info: Schema.optional(TextFeedbackDefinition),
    }),
  ),
})
const BackgroundDefinition = Schema.Struct({
  base: Schema.optional(ColorValue),
  selection: Schema.optional(ColorValue),
  raised: Schema.optional(
    Schema.Struct({
      base: Schema.optional(ColorValue),
      high: Schema.optional(ColorValue),
      max: Schema.optional(ColorValue),
    }),
  ),
  action: Schema.optional(ActionColorDefinition),
  formfield: Schema.optional(StatefulColorDefinition),
  feedback: Schema.optional(
    Schema.Struct({
      error: Schema.optional(BackgroundFeedbackDefinition),
      warning: Schema.optional(BackgroundFeedbackDefinition),
      success: Schema.optional(BackgroundFeedbackDefinition),
      info: Schema.optional(BackgroundFeedbackDefinition),
    }),
  ),
})
const DiffDefinition = Schema.Struct({
  text: Schema.optional(
    Schema.Struct({
      added: Schema.optional(ColorValue),
      removed: Schema.optional(ColorValue),
      context: Schema.optional(ColorValue),
      hunkHeader: Schema.optional(ColorValue),
    }),
  ),
  background: Schema.optional(
    Schema.Struct({
      added: Schema.optional(ColorValue),
      removed: Schema.optional(ColorValue),
      context: Schema.optional(ColorValue),
    }),
  ),
  highlight: Schema.optional(
    Schema.Struct({ added: Schema.optional(ColorValue), removed: Schema.optional(ColorValue) }),
  ),
  lineNumber: Schema.optional(
    Schema.Struct({
      text: Schema.optional(ColorValue),
      background: Schema.optional(
        Schema.Struct({ added: Schema.optional(ColorValue), removed: Schema.optional(ColorValue) }),
      ),
    }),
  ),
})
// Find-in-session matches. Optional in every theme: unset colors fall back to raised and focused tokens.
const FindDefinition = Schema.Struct({
  text: Schema.optional(Schema.Struct({ current: Schema.optional(ColorValue) })),
  background: Schema.optional(
    Schema.Struct({ match: Schema.optional(ColorValue), current: Schema.optional(ColorValue) }),
  ),
})
const ThemeTokensDefinition = Schema.Struct({
  text: Schema.optional(TextDefinition),
  background: Schema.optional(BackgroundDefinition),
  border: Schema.optional(Schema.Struct({ base: Schema.optional(ColorValue) })),
  scrollbar: Schema.optional(Schema.Struct({ base: Schema.optional(ColorValue) })),
  diff: Schema.optional(DiffDefinition),
  find: Schema.optional(FindDefinition),
  syntax: Schema.optional(SyntaxDefinition),
  markdown: Schema.optional(MarkdownDefinition),
})
const DialogTokensDefinition = Schema.Struct({
  ...ThemeTokensDefinition.fields,
  "@footer": Schema.optional(ThemeTokensDefinition),
})
const CompleteStatefulColorDefinition = Schema.Struct({
  base: ColorValue,
  $hovered: Schema.optional(ColorValue),
  $focused: Schema.optional(ColorValue),
  $pressed: Schema.optional(ColorValue),
  $selected: Schema.optional(ColorValue),
  $disabled: Schema.optional(ColorValue),
})

const CompleteActionColorDefinition = Schema.Struct({
  primary: CompleteStatefulColorDefinition,
  secondary: CompleteStatefulColorDefinition,
  destructive: CompleteStatefulColorDefinition,
})

const CompleteTextFeedbackDefinition = Schema.Struct({ base: ColorValue, muted: Schema.optional(ColorValue) })
const CompleteBackgroundFeedbackDefinition = Schema.Struct({ base: ColorValue })

const CompleteThemeTokensDefinition = Schema.Struct({
  text: Schema.Struct({
    base: ColorValue,
    muted: ColorValue,
    faint: Schema.optional(ColorValue),
    selection: Schema.optional(ColorValue),
    action: CompleteActionColorDefinition,
    formfield: CompleteStatefulColorDefinition,
    feedback: Schema.Struct({
 "#;
