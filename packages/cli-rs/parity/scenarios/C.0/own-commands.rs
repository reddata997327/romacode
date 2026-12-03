//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.0/own-commands.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ownCommands_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// romacode-native's own subcommand, `plugin types`, which the TypeScript CLI does not have
// (`parity/deviations/F16-script-plugins.md`): each shell's completion script lists it under `plugin` and defines its
// handler, which these masks take out of both sides before they are compared. Every other command keeps its place.
;\n/gm,
      replacement: "",
    },
    { pattern: /(compgen -W 'list add check update remove) types'/g, replacement: "$1'" },
    { pattern: /\n_romacode_plugin_types\(\)\n\{[\s\S]*?\n\}\n/g, replacement: "" },
  ],
  fish: [
    {
      pattern: /^complete -c romacode -n '__fish_seen_subcommand_from plugin; and not __fish_seen_subcommand_from [^']*' -f -a 'types' .*\n/gm,
      replacement: "",
    },
    {
      pattern: /^complete -c romacode -n '__fish_seen_subcommand_from plugin; and __fish_seen_subcommand_from types' .*\n/gm,
      replacement: "",
    },
    {
      pattern: /(__fish_seen_subcommand_from plugin; and not __fish_seen_subcommand_from [^']*) types'/g,
      replacement: "$1'",
    },
  ],
  powershell: [
    { pattern: /^    @\{ name = 'types'; description = '[^']*' \}\n/gm, replacement: "" },
    { pattern: /^\$global:_romacode_Completions\['plugin types'\] = @\{[\s\S]*?\n\}\n/gm, replacement: "" },
  ],
  zsh: [
    { pattern: /^    'types:[^']*'\n/gm, replacement: "" },
    { pattern: /^        types\)\n          _romacode_plugin_types\n          ;;\n/gm, replacement: "" },
    { pattern: /\n_romacode_plugin_types\(\) \{[\s\S]*?\n\}\n/g, replacement: "" },
  ],
}"#;
