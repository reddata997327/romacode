//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/host.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PluginInfo } from "@romacode/client/promise"
//   import { Cause, Exit, Predicate, Schema } from "effect"
//   import type { BuiltinStoreDeclaration } from "./builtin.js"
//   import type { Cleanup, OS, PluginOptions } from "./core.js"
//   import type { Declarations } from "./declarations.js"
//   import type { MainSetup } from "./plugin.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    pub stores: Option<String /* Readonly<Record<string, BuiltinStoreDeclaration>> */>,
    pub id: String,
    pub windowEntry: Option<String /* () => Promise<{ */>,
    pub default: String /* (ctx: never) => Cleanup | void */,
    pub mainEntry: Option<String /* () => Promise<{ */>,
}
// Original TypeScript signature (returns Entry[]).
pub fn compose(_entries: String /* Readonly<Record<string */, _Omit_Entry: String, __id____: String) {
    // return Object.entries(entries).map(([id, entry]) => ({ ...entry, id }))
}
pub fn runsOn(_declarations: String /* Pick<Declarations */, __os__: String, _os: OS) {
    // return !declarations.os || (!!os && declarations.os.includes(os))
}
pub fn pluginIconName(_plugin: String, _name: String) {
    // return `${plugin}:${name}` as const
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnableState {
    pub id: String,
    pub enabled: bool,
}
// Original TypeScript signature (returns InertModule).
pub fn pluginEnabled(_plugin____________The_plugin_s_id_________readonly_id__string_________Ships_with_the_app_________readonly_builtin__boolean____: String, _state: Vec<String /* readonly EnableState */>, _______if__plugin_builtin__return_true____return_state_find__item_____item_id_____plugin_id___enabled____true_________Node_s__builtinModules___which_a_window_cannot_import__bundles_may_name_them_with_or_without__node____const_nodeBuiltins___new_Set______assert______assert_strict______async_hooks______buffer______child_process______cluster______console______constants______crypto______dgram______diagnostics_channel______dns______dns_promises______domain______events______fs______fs_promises______http______http2______https______inspector______inspector_promises______module______net______os______path______path_posix______path_win32______perf_hooks______process______punycode______querystring______readline______readline_promises______repl______stream______stream_consumers______stream_promises______stream_web______string_decoder______sys______timers______timers_promises______tls______trace_events______tty______url______util______util_types______v8______vm______wasi______worker_threads______zlib______________Whether_only_the_desktop_app_s_main_process_provides_a_module___electron__and_Node_built_ins__A_window_gives_a____plugin_s____gui_experimental__bundle_an_inert_placeholder_for_it_________param_name___The_name_the_bundle_requires______returns_True_for__electron____node___names_and_Node_built_ins______export_function_mainOnlyModule_name__string______return_name______electron_____name_startsWith__node_______nodeBuiltins_has_name____________A_placeholder_for_a_module_that_exists_only_in_the_other_process__so_one_plugin____gui_experimental__bundle_runs_in____both__a_window_gets_one_for__electron__and_Node_built_ins__main_gets_one_for_Solid_and_the_window_only_modules_____Bundlers_hoist__require__calls_and_Solid_hoists_template_creation_to_module_scope__so_the_placeholder_accepts_any____property_read__call_or_construction_and_returns_itself__and_ignores_writes__It_is_never_a_thenable__so_a_promise____never_waits_on_it__and_nothing_is_an_instance_of_it__Code_that_actually_runs_in_the_wrong_process_gets_placeholders____back_instead_of_working_values__keep_each_process_s_code_in_its_entry_________param_name___The_module_s_name__shown_when_the_placeholder_is_converted_to_a_string______returns_The_placeholder______export_function_inertModule_name__string___InertModule_____const_label_____inert_module___name_______const_handler__ProxyHandler_InertModule__________get____key__________if__key______then___return_undefined________if__key_____Symbol_toPrimitive____key______toString___return_______label________if__key_____Symbol_hasInstance__return_______false________return_placeholder____________set________true______defineProperty________true______deleteProperty________true______apply________placeholder______construct________placeholder____________Each_placeholder_wraps_its_own_function: String, _so_nothing_one_bundle_does_to_it_reaches_another_s____const_placeholder___new_Proxy_InertModule__function_inert_______handler_____return_placeholder________A_placeholder__inertModule__returns__it_answers_every_property_read__call_and_construction_with_itself_____export_type_InertModule_________void______A_plugin_s____gui_experimental__bundle_as__evaluatePluginBundle__read_it_____export_interface_PluginBundle_________The_declarations_of_its__Plugin_define_: String, _checked__The_host_adds_the_server_plugin_s_id_______readonly_definition__Declarations_______Its_window__setup___undefined_in_a_plugin_for_main_only_______readonly_setup____ctx__never_____Cleanup___void_______Its__main__setup__undefined_in_a_plugin_for_windows_only_______readonly_main___MainSetup________The_process_that_evaluates_a_plugin_s____gui_experimental__bundle_with__evaluatePluginBundle______export_interface_PluginBundleHost_________Which_process_evaluates_the_bundle___window__or__main________readonly_process___window_____main_____________Returns_the_module_the_bundle_requires_____________param_name___The_module_name_the_bundle_passes_to__require_________returns_The_module_this_process_provides________throws_For_a_module_this_process_does_not_provide__________require_name__string___object___________Evaluates_a_plugin_s____gui_experimental__bundle__a_CommonJS_module_whose_default_export_is_its__Plugin_define___and____checks_it__the_declarations_the_host_reads_and_at_least_one_setup__Both_hosts_call_it__each_with_its_own__require______The_bundle_s_code_is_trusted_as_much_as_the_server_that_runs_the_app__which_already_loads_the_plugin_________param_code___The_bundle_s_CommonJS_code______param_host___The_process_evaluating_it______returns_The_checked_plugin______throws_When_evaluation_throws__the_default_export_is_not_a__Plugin_define__this_app_supports__or_it_has_no_setup______export_function_evaluatePluginBundle_code__string: String, _host__PluginBundleHost___PluginBundle_____const_module__BundleModule_____exports__________new_Function__require____module____exports___code__host_require__module__module_exports________export_default__compiles_to__exports_default_: String, _or_to__module_exports__itself_in_a_bundler_s_default_mode____const_plugin___Predicate_hasProperty_module_exports___default_____module_exports_default___module_exports____if___matchesPlugin_plugin____________The_decode_names_the_field_that_does_not_match__such_as_a_lazily_loaded_locale_or_an_unknown_OS______const_decoded___Schema_decodeUnknownExit_BundleDefinition__plugin______const_problem___Exit_isFailure_decoded____Cause_pretty_decoded_cause_____it_does_not_match_______throw_new_Error_________A_plugin_s___gui_experimental_bundle_must_default_export_a___Plugin_define___from____romacode_plugin_gui______problem_________________if___plugin_setup_____plugin_main______throw_new_Error__A_plugin_s_GUI_must_have_a_window__setup___a__main__setup__or_both______return_______definition__________os__plugin_os___________SAFETY___matchesPlugin__checked_each_store_s_scope_and_schema___is__keeps_the_declaration_whole________stores__plugin_stores_as_Declarations__stores__________icons__plugin_icons________i18n__plugin_i18n_________plugin_i18n__en__plugin_i18n_en________________________SAFETY__a_bundle_is_plain_JavaScript__a_function_is_all_the_host_can_check_of_a_setup______setup__plugin_setup_as_PluginBundle__setup___________SAFETY__as_above__for_the_main_setup______main__plugin_main_as_PluginBundle__main_______________The_CommonJS_module_a_bundle_fills_____type_BundleModule_____exports__object_______What_the_host_reads_of_a_plugin_s_GUI__checked_once_here__a_malformed_store_would_otherwise_throw_inside_the_host_s____shared_memos_and_take_every_plugin_down___is__checks_without_copying__const_Setup___Schema_declare_Predicate_isFunction___const_BundleDefinition___Schema_Struct_____os__Schema_optional_Schema_Array_Schema_Literals___macos____windows____linux_________stores__Schema_optional______Schema_Record________Schema_String________Schema_Struct___________scope__Schema_Literals___global____session_____________schema__Schema_declare_Schema_isSchema______________________________Each_icon_is_an_SVG_document_as_text__Only_a_window_can_parse_it__so_the_window_host_checks_the_document_itself____icons__Schema_optional_Schema_Record_Schema_String__Schema_String_________A_plugin_s_catalog_ships_every_locale_inline__only_built_ins_load_locales_lazily____i18n__Schema_optional_Schema_Record_Schema_String__Schema_Record_Schema_String__Schema_String_______setup__Schema_optional_Setup_____main__Schema_optional_Setup____: String) {
    // return [{ id: "romacode" }, ...builtins].every(
    //     (taken) => id !== taken.id && !id.startsWith(`${taken.id}.`) && !taken.id.startsWith(`${id}.`),
    //   )
}
pub fn mainOnlyModule(_name: String) {
    // return name === "electron" || name.startsWith("node:") || nodeBuiltins.has(name)
}
// Original TypeScript signature (returns InertModule).
pub fn inertModule(_name: String) {
    // const label = `[inert module ${name}]`
    //
    //   const handler: ProxyHandler<InertModule> = {
    //     get(_, key) {
    //       if (key === "then") return undefined
    //
    //       if (key === Symbol.toPrimitive || key === "toString") return () => label
    //
    //       if (key === Symbol.hasInstance) return () => false
    //
    //       return placeholder
    //     },
    //     set: () => true,
    //     defineProperty: () => true,
    //     deleteProperty: () => true,
    //     apply: () => placeholder,
    //     construct: () => placeholder,
    //   }
    //
    //   // Each placeholder wraps its own function, so nothing one bundle does to it reaches another's.
    //   const placeholder = new Proxy<InertModule>(function inert() {}, handler)
    //
    //   return placeholder
    // }
    //
    // /** A placeholder `inertModule` returns: it answers every property read, call and construction with itself. * /
    // export type InertModule = () => void
    //
    // /** A plugin's `./gui-experimental` bundle as `evaluatePluginBundle` read it. * /
    // export interface PluginBundle {
    //   /** The declarations of its `Plugin.define`, checked. The host adds the server plugin's id. * /
    //   readonly definition: Declarations
    //   /** Its window `setup`
}
pub type InertModule = String /* () => void */; // original: type InertModule = () => void
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginBundle {
    pub definition: Declarations,
    pub setup: Option<String /* (ctx: never) => Cleanup | void */>,
    pub main: Option<MainSetup>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginBundleHost {
    pub process: String /* "window" | "main" */,
}
// Original TypeScript signature (returns PluginBundle).
pub fn evaluatePluginBundle(_code: String, _host: PluginBundleHost) {
    // const module: BundleModule = { exports: {} }
    //
    //   new Function("require", "module", "exports", code)(host.require, module, module.exports)
    //   // `export default` compiles to `exports.default`, or to `module.exports` itself in a bundler's default mode.
    //   const plugin = Predicate.hasProperty(module.exports, "default") ? module.exports.default : module.exports
    //
    //   if (!matchesPlugin(plugin)) {
    //     // The decode names the field that does not match, such as a lazily loaded locale or an unknown OS.
    //     const decoded = Schema.decodeUnknownExit(BundleDefinition)(plugin)
    //     const problem = Exit.isFailure(decoded) ? Cause.pretty(decoded.cause) : "it does not match"
    //
    //     throw new Error(
    //       `A plugin's ./gui-experimental bundle must default-export a \`Plugin.define\` from \`@romacode/plugin/gui\`: ${problem}`,
    //     )
}
pub fn pluginIdAvailable(_id: String, _builtins: String /* readonly Pick<Entry */, __id____: String) {
    // return [{ id: "romacode" }, ...builtins].every(
    //     (taken) => id !== taken.id && !id.startsWith(`${taken.id}.`) && !taken.id.startsWith(`${id}.`),
    //   )
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BridgeLayout {
    pub visible: bool,
    pub bounds: Option<String /* { */>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub clip: Option<String /* NonNullable<BridgeLayout["bounds"]> */>,
    pub viewport: Option<String /* { */>,
    pub background: Option<String /* readonly [number, number, number, number] */>,
    pub radius: Option<f64>,
    pub border: Option<String /* { */>,
    pub color: String /* readonly [number, number, number, number] */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Installed {
    pub id: String,
    pub builtin: bool,
    pub enabled: bool,
    pub error: Option<String>,
    pub server: Option<bool>,
    pub tui: Option<bool>,
    pub unsupported: Option<bool>,
}
// Original TypeScript signature (returns plugin is PluginInfo &).
pub fn shipsPluginGui(_plugin: PluginInfo) {
    // /** The server plugin's id, which the host gives its GUI. * /
    //   readonly id: string
    // } {
    //   return !!plugin.id && plugin.source.type !== "builtin" && plugin.state.status === "active" && !!plugin.features.gui
    // }
    //
    // /** A plugin's GUI as main read it from the desktop app's own server: what every window evaluates. * /
    // export interface BridgePluginGui {
    //   /** The server plugin's id, which the host gives its GUI. * /
    //   readonly id: string
    //   /** The bundle's opaque revision; a new one makes a window evaluate the bundle again. * /
    //   readonly revision: string
    //   /** The bundle's CommonJS code. * /
    //   readonly code: string
    //   /** The plugin's options from `romacode.json`, its GUI's `ctx.options`. * /
    //   readonly options: PluginOptions
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BridgePluginGui {
    pub id: String,
    pub revision: String,
    pub code: String,
    pub options: PluginOptions,
    pub plugins: Vec<String /* readonly BridgePluginGui */>,
    pub reserved: Vec<String /* readonly string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BridgePluginGuis {
    pub plugins: Vec<String /* readonly BridgePluginGui */>,
    pub reserved: Vec<String /* readonly string */>,
    pub type: String /* "state" */,
    pub ipc: String,
    pub state: String,
    pub name: String,
    pub data: String,
    pub available: bool,
    pub list: Vec<String /* readonly Installed */>,
    pub focused: bool,
    pub items: Vec<String /* readonly BridgeMenubarItem */>,
    pub menu: String,
    pub id: String,
    pub label: String,
    pub after: Option<String>,
    pub enabled: bool,
    pub packaged: bool,
    pub input: String /* { */,
    pub method: String,
    pub signal: Option<String /* AbortSignal, */>,
    pub servers: String /* readonly { */,
    pub url: String,
    pub password: Option<String>,
    pub manager: String /* { */,
    pub initial: Option<Vec<String /* readonly EnableState */>>,
}
pub type BridgeMessage = String /* | {
      /** An Ipc's new state. 
      readonly type: "state"
      /** The Ipc's id. 
      readonly ipc: string
      /** The encoded state. 
      readonly state: unknown
    }
  | {
      /** An Ipc event. 
      readonly type: "event"
      /** The Ipc's id. 
      readonly ipc: string
      /** The event's name. 
      readonly name: string
      /** The encoded data. 
      readonly data: unknown
    }
  | {
      /** An Ipc's provider came or went. 
      readonly type: "available"
      /** The Ipc's id. 
      readonly ipc: string
      /** It is provided now. 
      readonly available: boolean
    }
  | {
      /** The installed list changed. 
      readonly type: "installed"
      /** The new list. 
      readonly list: readonly Installed[]
    }
  | {
      /** The window gained or lost focus */; // original: type BridgeMessage = | {
      /** An Ipc's new state. 
      readonly type: "state"
      /** The Ipc's id. 
      readonly ipc: string
      /** The encoded state. 
      readonly state: unknown
    }
  | {
      /** An Ipc event. 
      readonly type: "event"
      /** The Ipc's id. 
      readonly ipc: string
      /** The event's name. 
      readonly name: string
      /** The encoded data. 
      readonly data: unknown
    }
  | {
      /** An Ipc's provider came or went. 
      readonly type: "available"
      /** The Ipc's id. 
      readonly ipc: string
      /** It is provided now. 
      readonly available: boolean
    }
  | {
      /** The installed list changed. 
      readonly type: "installed"
      /** The new list. 
      readonly list: readonly Installed[]
    }
  | {
      /** The window gained or lost focus
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BridgeMenubarItem {
    pub menu: String,
    pub id: String,
    pub label: String,
    pub after: Option<String>,
    pub enabled: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bridge {
    pub packaged: bool,
    pub input: String /* { */,
    pub ipc: String,
    pub method: String,
    pub signal: Option<String /* AbortSignal, */>,
    pub available: bool,
    pub state: Option<String>,
    pub servers: String /* readonly { */,
    pub id: String,
    pub url: String,
    pub password: Option<String>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Host-internal contract between the renderer host (packages/app) and the main host (packages/desktop).
 * Plugins never use this directly; they use Ipc tokens.
 * Payloads are structured-clone values already encoded with the Ipc's schemas. The `ipc` fields name an Ipc by id.
 */











/**
 * A plugin as a host runs it: its id, its `Plugin.Declarations`, plus the setups the host loads lazily. A built-in's
 * entries are its `renderer.tsx` and `main.ts`; a plugin's `./gui-experimental` bundle becomes a window entry that
 * runs its `setup`.
 */


/**
 * Composes the app's built-in plugins for one process, the way the host lists them: each built-in's `Plugin.define`
 * declarations plus the entries the host loads lazily (`windowEntry`, `mainEntry`), under its id.
 *
 * @param entries - Every built-in of one process, by id, in the order the host lists them.
 * @returns The entries, each with its id.
 *
 * @example
 * ```ts
 * export const builtins = compose({ pairing: { ...pairing, mainEntry: () => import("./pairing/main") }, review })
 * ```
 */


/**
 * Whether a plugin runs on this system: it lists no OS, or lists this one. On the web, where no OS is known, only a
 * plugin that lists none runs. Both hosts apply it to built-ins and plugins alike.
 *
 * @param declarations - The plugin's declared `os`.
 * @param os - This system, or undefined on the web.
 * @returns True when the plugin runs here.
 */


/**
 * The app-wide name of an icon a plugin declared, `<plugin id>:<name>`, which `ctx.icons` gives the plugin as a
 * `PluginIconName`. Drafts, sent messages and stored layouts keep the name, so the format never changes. No name in
 * the app's icon catalog holds a colon.
 *
 * @param plugin - The plugin's id.
 * @param name - The icon's name in the plugin's `icons`.
 * @returns The name the app's icon component draws the artwork under.
 */


/** One explicit desktop enable-state row. An absent row means there is no setting under that id. */


/**
 * Resolves desktop enable state. A built-in always runs, whatever row is saved under its id; any other plugin follows
 * the row saved under its id, or is enabled when there is none. Both hosts use this rule, including a window's preload
 * snapshot.
 *
 * @param plugin - The plugin, and whether it ships with the app.
 * @param state - Explicit saved rows, or the manager's resolved list.
 * @returns Whether the plugin is enabled.
 */"#;
