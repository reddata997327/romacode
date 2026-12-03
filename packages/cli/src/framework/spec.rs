//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/framework/spec.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Command, type GlobalFlag } from "effect/cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: Name,
    pub spec: Spec,
    pub commands: Commands,
    pub aliases: String /* ReadonlyArray<Any> */,
}
pub type Any = String /* Node<string, Command.Command<any, any, any, any, any>, Children> */; // original: type Any = Node<string, Command.Command<any, any, any, any, any>, Children>
pub type Children = String /* Readonly<Record<string, Any>> */; // original: type Children = Readonly<Record<string, Any>>
pub fn make(_name: Name, _options: String /* Options<Config */, _Commands______: String) {
    // const aliases = options.aliases ?? []
    //   const params = options.params ?? ({} as Config)
    //   const command = Command.make(name, params)
    //   const described = options.description ? command.pipe(Command.withDescription(options.description)) : command
    //   const flagged = options.globalFlags?.length
    //     ? described.pipe(Command.withGlobalFlags(options.globalFlags))
    //     : described
    //   const listed = options.hidden ? flagged.pipe(Command.unlisted) : flagged
    //   // Effect supports a single native alias, shown inline as `name, alias` in help.
    //   // Extra aliases become sibling commands sharing params and subcommands.
    //   const spec = aliases.length > 0 ? listed.pipe(Command.withAlias(aliases[0])) : listed
    //   const commands = Object.fromEntries(
    //     (options.commands ?? []).map((command) => [command.name, command]),
    //   ) as ChildrenOf<Commands>
    //   const extra = aliases.slice(1).map((alias) => {
    //     const aliasCommand = Command.make(alias, params)
    //     const aliasDescribed = options.description
    //       ? aliasCommand.pipe(Command.withDescription(options.description))
    //       : aliasCommand
    //     const aliasSpec = options.globalFlags?.length
    //       ? aliasDescribed.pipe(Command.withGlobalFlags(options.globalFlags))
    //       : aliasDescribed
    //     return { name: alias, spec: options.hidden ? aliasSpec.pipe(Command.unlisted) : aliasSpec, commands, aliases: [] }
    //   })
    //   return {
    //     name,
    //     spec,
    //     commands,
    //     aliases: extra,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Options<Config extends Command.Command.Config, Commands extends ReadonlyArray<Any>> = {
  readonly description?: string
  readonly aliases?: ReadonlyArray<string>
  // Hidden commands still parse, but stay out of parent help, completions and typo suggestions.
  readonly hidden?: boolean
  readonly params?: Config
  readonly globalFlags?: ReadonlyArray<GlobalFlag.GlobalFlag<any>>
  readonly commands?: Commands
}





type ChildrenOf<Commands extends ReadonlyArray<Any>> = {
  readonly [Node in Commands[number] as Node["name"]]: Node
}"#;
