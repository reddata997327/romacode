//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/config/v1/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createBindingLookup } from "@romatui/keymap/extras"
//   import { Schema } from "effect"
//   import { createContext, type JSX, useContext } from "solid-js"
//   import { TuiKeybind } from "./keybind"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const AttentionSoundName_SOURCE: &str = r#"Schema.Literals([
  "default",
  "question",
  "permission",
  "error",
  "done",
  "subagent_done",
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AttentionSoundName = String /* Schema.Schema.Type<typeof AttentionSoundName> */; // original: type AttentionSoundName = Schema.Schema.Type<typeof AttentionSoundName>
pub const PluginOptions_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Unknown)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PluginSpec_SOURCE: &str = r#"Schema.Union([Schema.String, Schema.mutable(Schema.Tuple([Schema.String, PluginOptions]))])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const LeaderTimeoutDefault: i64 = 2000;
pub const LeaderTimeout_SOURCE: &str = r#"Schema.Int.check(Schema.isGreaterThan(0)).annotate({
  description: "Leader key timeout in milliseconds",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ScrollSpeed_SOURCE: &str = r#"Schema.Number.check(Schema.isGreaterThanOrEqualTo(0.001))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ScrollAcceleration_SOURCE: &str = r#"Schema.Struct({
  enabled: Schema.Boolean.annotate({ description: "Enable scroll acceleration" }),
}).annotate({ description: "Scroll acceleration settings" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DiffStyle_SOURCE: &str = r#"Schema.Literals(["auto", "stacked"]).annotate({
  description: "Control diff rendering style: 'auto' adapts to terminal width, 'stacked' always shows single column",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const AttentionSounds_SOURCE: &str = r#"Schema.Record(AttentionSoundName, Schema.optionalKey(Schema.String))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AttentionSoundPaths = String /* Schema.Schema.Type<typeof AttentionSounds> */; // original: type AttentionSoundPaths = Schema.Schema.Type<typeof AttentionSounds>
pub const Attention_SOURCE: &str = r#"Schema.Struct({
  enabled: Schema.optional(Schema.Boolean),
  notifications: Schema.optional(Schema.Boolean),
  sound: Schema.optional(Schema.Boolean),
  volume: Schema.optional(Schema.Number.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(1))),
  sound_pack: Schema.optional(Schema.String),
  sounds: Schema.optional(AttentionSounds),
}).annotate({ description: "Attention notification and sound settings" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Cursor_SOURCE: &str = r#"Schema.Struct({
  style: Schema.optional(Schema.Literals(["block", "underline", "line", "default"])).annotate({
    description: "Cursor shape. Use 'default' to preserve the terminal setting",
  }),
  blinking: Schema.optional(Schema.Boolean).annotate({
    description: "Whether the cursor blinks. Has no effect when style is 'default'",
  }),
}).annotate({ description: "Terminal cursor settings" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Prompt_SOURCE: &str = r#"Schema.Struct({
  max_height: Schema.optional(PromptSize).annotate({ description: "Prompt textarea max height" }),
  max_width: Schema.optional(Schema.Union([PromptSize, Schema.Literal("auto")])).annotate({
    description: "Home prompt max width: a positive integer for a fixed cap, or 'auto' to scale with terminal width",
  }),
}).annotate({ description: "Prompt size settings" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Info_SOURCE: &str = r#"Schema.Struct({
  $schema: Schema.optional(Schema.String),
  theme: Schema.optional(Schema.String),
  keybinds: Schema.optional(TuiKeybind.KeybindOverrides),
  plugin: Schema.optional(Schema.Array(PluginSpec)),
  plugin_enabled: Schema.optional(Schema.Record(Schema.String, Schema.Boolean)),
  leader_timeout: Schema.optional(LeaderTimeout),
  attention: Schema.optional(Attention),
  prompt: Schema.optional(Prompt),
  scroll_speed: Schema.optional(ScrollSpeed).annotate({ description: "TUI scroll speed" }),
  scroll_acceleration: Schema.optional(ScrollAcceleration),
  diff_style: Schema.optional(DiffStyle),
  mouse: Schema.optional(Schema.Boolean).annotate({ description: "Enable or disable mouse capture (default: true)" }),
  cursor: Schema.optional(Cursor),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* Schema.Schema.Type<typeof Info> */; // original: type Info = Schema.Schema.Type<typeof Info>
pub type Resolved = String /* Omit<Info, "attention" | "cursor" | "keybinds" | "leader_timeout" | "mouse"> & {
  attention: {
    enabled: boolean
    notifications: boolean
    sound: boolean
    volume: number
    sound_pack: string
    sounds: AttentionSoundPaths
  }
  keybinds: TuiKeybind.BindingLookupView
  leader_timeout: number
  mouse: boolean
  cursor?: {
    style: "block" | "underline" | "line" | "default"
    blinking: boolean
  }
} */; // original: type Resolved = Omit<Info, "attention" | "cursor" | "keybinds" | "leader_timeout" | "mouse"> & {
  attention: {
    enabled: boolean
    notifications: boolean
    sound: boolean
    volume: number
    sound_pack: string
    sounds: AttentionSoundPaths
  }
  keybinds: TuiKeybind.BindingLookupView
  leader_timeout: number
  mouse: boolean
  cursor?: {
    style: "block" | "underline" | "line" | "default"
    blinking: boolean
  }
}
pub const ResolveOptions_SOURCE: &str = r#"Schema.Struct({
  terminalSuspend: Schema.Boolean,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ResolveOptions = String /* Schema.Schema.Type<typeof ResolveOptions> */; // original: type ResolveOptions = Schema.Schema.Type<typeof ResolveOptions>
// Original TypeScript signature (returns Resolved).
pub fn resolve(_input: Info, _options: ResolveOptions) {
    // const keybinds: TuiKeybind.KeybindOverrides = { ...input.keybinds }
    //   if (!options.terminalSuspend) {
    //     keybinds.terminal_suspend = "none"
    //     if (keybinds.input_undo === undefined) {
    //       const inputUndo = TuiKeybind.defaultValue("input_undo")
    //       keybinds.input_undo = ["ctrl+z", ...(typeof inputUndo === "string" ? inputUndo.split(",") : [])]
    //         .filter((value, index, values) => values.indexOf(value) === index)
    //         .join(",")
    //     }
    //   }
    //
    //   return {
    //     ...input,
    //     attention: {
    //       enabled: input.attention?.enabled ?? false,
    //       notifications: input.attention?.notifications ?? true,
    //       sound: input.attention?.sound ?? true,
    //       volume: input.attention?.volume ?? 0.4,
    //       sound_pack: input.attention?.sound_pack ?? "romacode.default",
    //       sounds: input.attention?.sounds ?? {},
    //     },
    //     keybinds: createBindingLookup(TuiKeybind.toBindingConfig(TuiKeybind.parse(keybinds)), {
    //       commandMap: TuiKeybind.CommandMap,
    //       bindingDefaults: TuiKeybind.bindingDefaults(),
    //     }),
    //     leader_timeout: input.leader_timeout ?? LeaderTimeoutDefault,
    //     mouse: input.mouse ?? true,
    //     cursor: input.cursor
    //       ? {
    //           style: input.cursor.style ?? "block",
    //           blinking: input.cursor.blinking ?? true,
    //         }
    //       : undefined,
    //   }
}
pub fn TuiConfigProvider(_props: String /* { config: Resolved; children: JSX.Element } */) {
    // return <ConfigContext.Provider value={props.config}>{props.children}</ConfigContext.Provider>
}
pub fn useTuiConfig() {
    // const value = useContext(ConfigContext)
    //   if (!value) throw new Error("TuiConfigProvider is missing")
    //   return value
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PromptSize = Schema.Int.check(Schema.isGreaterThan(0))


const ConfigContext = createContext<Resolved>()"#;
