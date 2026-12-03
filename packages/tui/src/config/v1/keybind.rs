//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/config/v1/keybind.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { KeyEvent, Renderable } from "@opentui/core"
//   import type { Binding } from "@opentui/keymap"
//   import type { BindingCommandMap, BindingConfig, BindingDefaults } from "@opentui/keymap/extras"
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const BindingValueSchema_SOURCE: &str = r#"Schema.Union([
  Schema.Literal(false),
  Schema.Literal("none"),
  BindingItem,
  Schema.Array(BindingItem),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type BindingValueSchema = String /* Schema.Schema.Type<typeof BindingValueSchema> */; // original: type BindingValueSchema = Schema.Schema.Type<typeof BindingValueSchema>
pub const LeaderDefault: &str = "ctrl+x";
pub const Definitions_SOURCE: &str = r#"{
  leader: keybind(LeaderDefault, "Leader key for keybind combinations"),

  app_exit: keybind("ctrl+c,ctrl+d,<leader>q", "Exit the application"),
  app_debug: keybind("none", "Toggle debug panel"),
  app_console: keybind("none", "Toggle console"),
  app_heap_snapshot: keybind("none", "Write heap snapshot"),
  app_toggle_animations: keybind("none", "Toggle animations"),
  app_toggle_file_context: keybind("none", "Toggle file context"),
  app_toggle_diffwrap: keybind("none", "Toggle diff wrapping"),
  app_toggle_paste_summary: keybind("none", "Toggle paste summary"),
  command_list: keybind("ctrl+p", "List available commands"),
  help_show: keybind("none", "Open help dialog"),
  docs_open: keybind("none", "Open documentation"),
  diff_open: keybind("none", "Open diff viewer"),
  diff_close: keybind("escape,q", "Close diff viewer"),
  diff_toggle: keybind("enter,space", "Toggle diff viewer item"),
  diff_expand: keybind("right", "Expand diff viewer item"),
  diff_expand_all: keybind("E", "Expand all diff viewer folders"),
  diff_collapse: keybind("left", "Collapse diff viewer item"),
  diff_switch_focus: keybind("tab", "Switch diff viewer focus"),
  diff_next_hunk: keybind("]", "Jump to next diff hunk"),
  diff_previous_hunk: keybind("[", "Jump to previous diff hunk"),
  diff_next_file: keybind("n", "Jump to next diff file"),
  diff_previous_file: keybind("p", "Jump to previous diff file"),
  diff_toggle_file_tree: keybind("b", "Toggle diff viewer file tree"),
  diff_single_pa ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const KeybindOverrides_SOURCE: &str = r#"Schema.Struct(
  Object.fromEntries(
    Object.entries(Definitions).map(([name, item]) => [
      name,
      Schema.optional(BindingValueSchema).annotate({ description: item.description }),
    ]),
  ),
).annotate({ description: "TUI keybinding overrides" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandMapItem {
    pub app_exit: String,
    pub app_debug: String,
    pub app_console: String,
    pub app_heap_snapshot: String,
    pub app_toggle_animations: String,
    pub app_toggle_file_context: String,
    pub app_toggle_diffwrap: String,
    pub app_toggle_paste_summary: String,
    pub command_list: String,
    pub help_show: String,
    pub docs_open: String,
    pub diff_open: String,
    pub diff_close: String,
    pub diff_toggle: String,
    pub diff_expand: String,
    pub diff_expand_all: String,
    pub diff_collapse: String,
    pub diff_switch_focus: String,
    pub diff_next_hunk: String,
    pub diff_previous_hunk: String,
    pub diff_next_file: String,
    pub diff_previous_file: String,
    pub diff_toggle_file_tree: String,
    pub diff_single_patch: String,
    pub diff_switch_source: String,
    pub diff_toggle_view: String,
    pub diff_help: String,
    pub editor_open: String,
    pub theme_list: String,
    pub theme_switch_mode: String,
    pub theme_mode_lock: String,
    pub sidebar_toggle: String,
    pub scrollbar_toggle: String,
    pub status_view: String,
    pub debug_view: String,
    pub session_export: String,
    pub session_copy: String,
    pub session_move: String,
    pub session_new: String,
    pub session_list: String,
    pub open_menu: String,
    pub session_tab_next: String,
    pub session_tab_previous: String,
    pub session_tab_next_unread: String,
    pub session_tab_previous_unread: String,
    pub session_tab_close: String,
    pub session_tab_reopen: String,
    pub session_timeline: String,
    pub session_fork: String,
    pub session_rename: String,
    pub session_delete: String,
    pub session_share: String,
    pub session_unshare: String,
    pub session_interrupt: String,
    pub session_background: String,
    pub session_compact: String,
    pub session_queued_prompts: String,
    pub queued_prompt_delete: String,
    pub session_child_first: String,
    pub session_parent: String,
    pub session_pin_toggle: String,
    pub session_quick_switch_1: String,
    pub session_quick_switch_2: String,
    pub session_quick_switch_3: String,
    pub session_quick_switch_4: String,
    pub session_quick_switch_5: String,
    pub session_quick_switch_6: String,
    pub session_quick_switch_7: String,
    pub session_quick_switch_8: String,
    pub session_quick_switch_9: String,
    pub session_tab_select_1: String,
    pub session_tab_select_2: String,
    pub session_tab_select_3: String,
    pub session_tab_select_4: String,
    pub session_tab_select_5: String,
    pub session_tab_select_6: String,
    pub session_tab_select_7: String,
    pub session_tab_select_8: String,
    pub session_tab_select_9: String,
    pub session_tab_select_10: String,
    pub stash_delete: String,
    pub model_provider_list: String,
    pub model_favorite_toggle: String,
    pub model_list: String,
    pub model_cycle_recent: String,
    pub model_cycle_recent_reverse: String,
    pub model_cycle_favorite: String,
    pub model_cycle_favorite_reverse: String,
    pub mcp_list: String,
    pub provider_connect: String,
    pub agent_list: String,
    pub agent_cycle: String,
    pub agent_cycle_reverse: String,
    pub variant_cycle: String,
    pub variant_list: String,
    pub messages_page_up: String,
    pub messages_page_down: String,
    pub messages_line_up: String,
    pub messages_line_down: String,
    pub messages_half_page_up: String,
    pub messages_half_page_down: String,
    pub messages_first: String,
    pub messages_last: String,
    pub messages_next: String,
    pub messages_previous: String,
    pub messages_next_user: String,
    pub messages_previous_user: String,
    pub messages_last_user: String,
    pub messages_copy: String,
    pub messages_undo: String,
    pub messages_redo: String,
    pub display_thinking: String,
    pub prompt_submit: String,
    pub prompt_queue: String,
    pub prompt_editor_context_clear: String,
    pub prompt_images_view: String,
    pub prompt_skills: String,
    pub prompt_stash: String,
    pub prompt_stash_pop: String,
    pub prompt_stash_list: String,
    pub input_clear: String,
    pub input_paste: String,
    pub input_submit: String,
    pub input_newline: String,
    pub input_move_left: String,
    pub input_move_right: String,
    pub input_move_up: String,
    pub input_move_down: String,
    pub input_select_left: String,
    pub input_select_right: String,
    pub input_select_up: String,
    pub input_select_down: String,
    pub input_line_home: String,
    pub input_line_end: String,
    pub input_select_line_home: String,
    pub input_select_line_end: String,
    pub input_visual_line_home: String,
    pub input_visual_line_end: String,
    pub input_select_visual_line_home: String,
    pub input_select_visual_line_end: String,
    pub input_buffer_home: String,
    pub input_buffer_end: String,
    pub input_select_buffer_home: String,
    pub input_select_buffer_end: String,
    pub input_delete_line: String,
    pub input_delete_to_line_end: String,
    pub input_delete_to_line_start: String,
    pub input_backspace: String,
    pub input_delete: String,
    pub input_undo: String,
    pub input_redo: String,
    pub input_word_forward: String,
    pub input_word_backward: String,
    pub input_select_word_forward: String,
    pub input_select_word_backward: String,
    pub input_delete_word_forward: String,
    pub input_delete_word_backward: String,
    pub input_select_all: String,
    pub history_previous: String,
    pub history_next: String,
    pub terminal_suspend: String,
    pub terminal_title_toggle: String,
}

pub fn CommandMap() -> Vec<CommandMapItem> {
    vec![
        CommandMapItem { app_exit: "app.exit", app_debug: "app.debug", app_console: "app.console", app_heap_snapshot: "app.heap_snapshot", app_toggle_animations: "app.toggle.animations", app_toggle_file_context: "app.toggle.file_context", app_toggle_diffwrap: "app.toggle.diffwrap", app_toggle_paste_summary: "app.toggle.paste_summary", command_list: "command.palette.show", help_show: "help.show", docs_open: "docs.open", diff_open: "diff.open", diff_close: "diff.close", diff_toggle: "diff.toggle", diff_expand: "diff.expand", diff_expand_all: "diff.expand_all", diff_collapse: "diff.collapse", diff_switch_focus: "diff.switch_focus", diff_next_hunk: "diff.next_hunk", diff_previous_hunk: "diff.previous_hunk", diff_next_file: "diff.next_file", diff_previous_file: "diff.previous_file", diff_toggle_file_tree: "diff.toggle_file_tree", diff_single_patch: "diff.single_patch", diff_switch_source: "diff.switch_source", diff_toggle_view: "diff.toggle_view", diff_help: "diff.help", editor_open: "prompt.editor", theme_list: "theme.switch", theme_switch_mode: "theme.switch_mode", theme_mode_lock: "theme.mode.lock", sidebar_toggle: "session.sidebar.toggle", scrollbar_toggle: "session.toggle.scrollbar", status_view: "romacode.status", debug_view: "romacode.debug", session_export: "session.export", session_copy: "session.copy", session_move: "session.move", session_new: "session.new", session_list: "session.list", open_menu: "open.menu", session_tab_next: "session.tab.next", session_tab_previous: "session.tab.previous", session_tab_next_unread: "session.tab.next_unread", session_tab_previous_unread: "session.tab.previous_unread", session_tab_close: "session.tab.close", session_tab_reopen: "session.tab.reopen", session_timeline: "session.timeline", session_fork: "session.fork", session_rename: "session.rename", session_delete: "session.delete", session_share: "session.share", session_unshare: "session.unshare", session_interrupt: "session.interrupt", session_background: "session.background", session_compact: "session.compact", session_queued_prompts: "session.queued_prompts", queued_prompt_delete: "queued_prompt.delete", session_child_first: "session.child.first", session_parent: "session.parent", session_pin_toggle: "session.pin.toggle", session_quick_switch_1: "session.quick_switch.1", session_quick_switch_2: "session.quick_switch.2", session_quick_switch_3: "session.quick_switch.3", session_quick_switch_4: "session.quick_switch.4", session_quick_switch_5: "session.quick_switch.5", session_quick_switch_6: "session.quick_switch.6", session_quick_switch_7: "session.quick_switch.7", session_quick_switch_8: "session.quick_switch.8", session_quick_switch_9: "session.quick_switch.9", session_tab_select_1: "session.tab.select.1", session_tab_select_2: "session.tab.select.2", session_tab_select_3: "session.tab.select.3", session_tab_select_4: "session.tab.select.4", session_tab_select_5: "session.tab.select.5", session_tab_select_6: "session.tab.select.6", session_tab_select_7: "session.tab.select.7", session_tab_select_8: "session.tab.select.8", session_tab_select_9: "session.tab.select.9", session_tab_select_10: "session.tab.select.10", stash_delete: "stash.delete", model_provider_list: "model.dialog.provider", model_favorite_toggle: "model.dialog.favorite", model_list: "model.list", model_cycle_recent: "model.cycle_recent", model_cycle_recent_reverse: "model.cycle_recent_reverse", model_cycle_favorite: "model.cycle_favorite", model_cycle_favorite_reverse: "model.cycle_favorite_reverse", mcp_list: "mcp.list", provider_connect: "provider.connect", agent_list: "agent.list", agent_cycle: "agent.cycle", agent_cycle_reverse: "agent.cycle.reverse", variant_cycle: "variant.cycle", variant_list: "variant.list", messages_page_up: "session.page.up", messages_page_down: "session.page.down", messages_line_up: "session.line.up", messages_line_down: "session.line.down", messages_half_page_up: "session.half.page.up", messages_half_page_down: "session.half.page.down", messages_first: "session.first", messages_last: "session.last", messages_next: "session.message.next", messages_previous: "session.message.previous", messages_next_user: "session.message.user.next", messages_previous_user: "session.message.user.previous", messages_last_user: "session.messages_last_user", messages_copy: "messages.copy", messages_undo: "session.undo", messages_redo: "session.redo", display_thinking: "session.toggle.thinking", prompt_submit: "prompt.submit", prompt_queue: "prompt.queue", prompt_editor_context_clear: "prompt.editor_context.clear", prompt_images_view: "prompt.images.view", prompt_skills: "prompt.skills", prompt_stash: "prompt.stash", prompt_stash_pop: "prompt.stash.pop", prompt_stash_list: "prompt.stash.list", input_clear: "prompt.clear", input_paste: "prompt.paste", input_submit: "input.submit", input_newline: "input.newline", input_move_left: "input.move.left", input_move_right: "input.move.right", input_move_up: "input.move.up", input_move_down: "input.move.down", input_select_left: "input.select.left", input_select_right: "input.select.right", input_select_up: "input.select.up", input_select_down: "input.select.down", input_line_home: "input.line.home", input_line_end: "input.line.end", input_select_line_home: "input.select.line.home", input_select_line_end: "input.select.line.end", input_visual_line_home: "input.visual.line.home", input_visual_line_end: "input.visual.line.end", input_select_visual_line_home: "input.select.visual.line.home", input_select_visual_line_end: "input.select.visual.line.end", input_buffer_home: "input.buffer.home", input_buffer_end: "input.buffer.end", input_select_buffer_home: "input.select.buffer.home", input_select_buffer_end: "input.select.buffer.end", input_delete_line: "input.delete.line", input_delete_to_line_end: "input.delete.to.line.end", input_delete_to_line_start: "input.delete.to.line.start", input_backspace: "input.backspace", input_delete: "input.delete", input_undo: "input.undo", input_redo: "input.redo", input_word_forward: "input.word.forward", input_word_backward: "input.word.backward", input_select_word_forward: "input.select.word.forward", input_select_word_backward: "input.select.word.backward", input_delete_word_forward: "input.delete.word.forward", input_delete_word_backward: "input.delete.word.backward", input_select_all: "input.select.all", history_previous: "prompt.history.previous", history_next: "prompt.history.next", terminal_suspend: "terminal.suspend", terminal_title_toggle: "terminal.title.toggle" },
    ]
}
pub type Keybinds = String; // original interface had only unsupported members
pub type KeybindOverrides = String /* Partial<Keybinds> */; // original: type KeybindOverrides = Partial<Keybinds>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BindingLookupView {
    pub bindings: Vec<String /* readonly Binding<Renderable, KeyEvent> */>,
}
// Original TypeScript signature (returns BindingConfig<Renderable, KeyEvent>).
pub fn toBindingConfig(_keybinds: Keybinds) {
    // return Object.fromEntries(Object.entries(keybinds)) as BindingConfig<Renderable, KeyEvent>
}
pub fn defaultValue(_name: KeybindName) {
    // return Definitions[name].default
}
// Original TypeScript signature (returns Keybinds).
pub fn parse(_keybinds: KeybindOverrides) {
    // const invalid = unknownKeys(keybinds)
    //   if (invalid.length) throw new Error(`Unrecognized keybind${invalid.length === 1 ? "" : "s"}: ${invalid.join(", ")}`)
    //   return Object.fromEntries(
    //     Object.entries(Definitions).map(([name, item]) => {
    //       const value = decodeBindingValue(keybinds[name as KeybindName] ?? item.default)
    //       // "none" inside an array disables that entry instead of becoming the key sequence n-o-n-e.
    //       return [name, Array.isArray(value) ? value.filter((entry) => entry !== "none") : value]
    //     }),
    //   ) as Keybinds
}
pub fn unknownKeys(_input: String) {
    // return Object.keys(input).filter((key) => !KeybindNames.has(key))
}
// Original TypeScript signature (returns BindingDefaults<Renderable, KeyEvent>).
pub fn bindingDefaults() {
    // return ({ command, binding }) => {
    //     if (binding.desc !== undefined) return
    //     return { desc: CommandDescriptions[command] }
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const KeyStroke = Schema.Struct({
  name: Schema.String,
  ctrl: Schema.optional(Schema.Boolean),
  shift: Schema.optional(Schema.Boolean),
  meta: Schema.optional(Schema.Boolean),
  super: Schema.optional(Schema.Boolean),
  hyper: Schema.optional(Schema.Boolean),
})

const BindingObject = Schema.StructWithRest(
  Schema.Struct({
    key: Schema.Union([Schema.String, KeyStroke]),
    event: Schema.optional(Schema.Literals(["press", "release"])),
    preventDefault: Schema.optional(Schema.Boolean),
    fallthrough: Schema.optional(Schema.Boolean),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)

const BindingItem = Schema.Union([Schema.String, KeyStroke, BindingObject])
type Definition = {
  default: BindingValueSchema
  description: string
}

const keybind = (value: Definition["default"], description: string): Definition => ({ default: value, description })

type KeybindName = keyof typeof Definitions
const KeybindNames = new Set<string>(Object.keys(Definitions))

const CommandDescriptions = Object.fromEntries(
  Object.entries(Definitions).map(([name, item]) => [
    CommandMap[name as keyof typeof CommandMap] ?? name,
    item.description,
  ]),
) as Record<string, string>



const decodeBindingValue = Schema.decodeUnknownSync(BindingValueSchema)"#;
