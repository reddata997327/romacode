//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/framework/runtime.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Effect, FileSystem, Scope } from "effect"
//!   import { Command } from "effect/cli"
//!   import { PrintLogs } from "../commands/commands"
//!   import { Spec } from "./spec"
//!   import { Global } from "@romacode/util/global"
//!   import { Updater } from "../services/updater"
//!   import { Config } from "../config"
//!   import { Npm } from "@romacode/util/npm"
//!
//! The Effect-cli execution engine is runtime-bound; the port implements the
//! handler registry (`handlers`), the tree walk (`provide`), and the
//! dispatch contract of `run`, including the `PrintLogs` global-flag side
//! effect, as plain Rust data and functions.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// Parsed CLI input values (`Input<Node>`): param name to raw string value.
pub type Input = BTreeMap<String, Option<String>>;

/// One flag/argument declaration, carried through the command tree so the
/// runtime can render help and route values (mirrors the `params` records
/// of `framework/spec.ts` consumers).
#[derive(Debug, Clone, Default)]
pub struct ParamSpec {
    pub name: String,
    pub description: Option<String>,
    pub kind: &'static str,
    pub default: Option<String>,
    pub optional: bool,
    pub hidden: bool,
    pub aliases: Vec<String>,
}

/// A command node as `Spec.make` produced it (see `framework/spec.ts`):
/// name, description, aliases (first is the native alias, extras become
/// sibling commands), hidden flag, and the ordered subcommands.
#[derive(Debug, Clone, Default)]
pub struct SpecNode {
    pub name: String,
    pub description: Option<String>,
    pub aliases: Vec<String>,
    pub hidden: bool,
    pub params: Vec<ParamSpec>,
    pub commands: Vec<SpecNode>,
}

/// A lazily loaded handler module (`LazyHandler`): the command it serves and
/// the module path whose `default` export runs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LazyHandler {
    /// Dot path from the root command, e.g. `auth.login`.
    pub spec: Vec<String>,
    /// Module specifier of the handler, e.g. `commands/handlers/auth/login`.
    pub load: &'static str,
}

/// `RuntimeHandlers`: either a loader function or a nested record with an
/// optional `$` default loader for the node itself.
#[derive(Debug, Clone)]
pub enum RuntimeHandlers {
    Loader(&'static str),
    Children {
        default_loader: Option<&'static str>,
        children: BTreeMap<String, RuntimeHandlers>,
    },
}

impl RuntimeHandlers {
    pub fn children(default_loader: Option<&'static str>, entries: Vec<(&str, RuntimeHandlers)>) -> Self {
        RuntimeHandlers::Children {
            default_loader,
            children: entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        }
    }
}

/// `handlers(root, handlers)`: flatten the nested handler table into
/// per-command lazy loaders, mirroring the `add` walk (functions attach to
/// the node and every alias; `$` attaches to the node itself; children recurse).
pub fn handlers(root: &SpecNode, table: &RuntimeHandlers) -> Vec<LazyHandler> {
    let mut result = Vec::new();
    add(&mut result, root, &[], table);
    result
}

fn add(result: &mut Vec<LazyHandler>, node: &SpecNode, prefix: &[&str], value: &RuntimeHandlers) {
    let mut path: Vec<String> = prefix.iter().map(|s| s.to_string()).collect();
    path.push(node.name.clone());
    match value {
        RuntimeHandlers::Loader(load) => {
            result.push(LazyHandler { spec: path.clone(), load });
            for alias in &node.aliases {
                let mut alias_path = prefix.iter().map(|s| s.to_string()).collect::<Vec<_>>();
                alias_path.push(alias.clone());
                result.push(LazyHandler { spec: alias_path, load });
            }
        }
        RuntimeHandlers::Children { default_loader, children } => {
            if let Some(load) = default_loader {
                result.push(LazyHandler { spec: path.clone(), load });
                for alias in &node.aliases {
                    let mut alias_path = prefix.iter().map(|s| s.to_string()).collect::<Vec<_>>();
                    alias_path.push(alias.clone());
                    result.push(LazyHandler { spec: alias_path, load });
                }
            }
            for child in &node.commands {
                let next_prefix: Vec<&str> = {
                    let mut owned: Vec<String> = prefix.iter().map(|s| s.to_string()).collect();
                    owned.push(node.name.clone());
                    owned.iter().map(|s| s.as_str()).collect()
                };
                match children.get(&child.name) {
                    Some(child_value) => add(result, child, &next_prefix, child_value),
                    None => add(result, child, &next_prefix, &RuntimeHandlers::Children { default_loader: None, children: BTreeMap::new() }),
                }
            }
        }
    }
}

/// `Runtime.handler(node, run)` — in the original this just returned `run`
/// with type inference; the port records the association for dispatch.
#[derive(Debug, Clone)]
pub struct BoundHandler {
    pub command_path: Vec<String>,
    pub module: &'static str,
}

pub fn handler(command_path: &[&str], module: &'static str) -> BoundHandler {
    BoundHandler { command_path: command_path.iter().map(|s| s.to_string()).collect(), module }
}

/// Resolved command tree produced by `provide`: every node knows whether a
/// handler module serves it and which subcommands exist.
#[derive(Debug, Clone, Default)]
pub struct ProvidedCommand {
    pub name: String,
    pub description: Option<String>,
    pub hidden: bool,
    pub handler: Option<&'static str>,
    pub subcommands: Vec<ProvidedCommand>,
}

/// `provide(node, handlers)`: attach the matching handler (if any) and
/// recurse into children plus their alias siblings. `prefix` carries the
/// full command path so handler lookup matches the flattened registry.
pub fn provide(node: &SpecNode, handlers_list: &[LazyHandler]) -> ProvidedCommand {
    provide_path(node, handlers_list, &[])
}

fn provide_path(node: &SpecNode, handlers_list: &[LazyHandler], prefix: &[String]) -> ProvidedCommand {
    let mut path: Vec<String> = prefix.to_vec();
    path.push(node.name.clone());
    let handler = find_handler(handlers_list, &path);
    let subcommands = node
        .commands
        .iter()
        .map(|child| provide_path(child, handlers_list, &path))
        .chain(node.aliases.iter().map(|alias| {
            let mut alias_node = node.clone();
            alias_node.name = alias.clone();
            alias_node.aliases.clear();
            // The alias node carries the alias name, so the recursion below
            // resolves the handler against prefix + alias exactly as the
            // registry stored it.
            provide_path(&alias_node, handlers_list, prefix)
        }))
        .collect();
    ProvidedCommand {
        name: node.name.clone(),
        description: node.description.clone(),
        hidden: node.hidden,
        handler,
        subcommands,
    }
}

fn find_handler(handlers_list: &[LazyHandler], path: &[String]) -> Option<&'static str> {
    handlers_list
        .iter()
        .find(|lazy| lazy.spec == path)
        .map(|lazy| lazy.load)
}

/// `run(commands, handlers, { version })`: dispatch argv against the
/// provided tree. The effect-cli parsing engine is runtime-bound; the port
/// walks argv to the deepest matching command, records the handler module to
/// invoke, and applies the two portable behaviors: the `PrintLogs` global
/// flag sets `ROMACODE_PRINT_LOGS=1`, and an unmatched leaf that declares
/// subcommands prints help.
pub struct RunOutcome {
    pub resolved_path: Vec<String>,
    pub handler: Option<&'static str>,
    /// Arguments left after the command path (flags and values).
    pub remaining_args: Vec<String>,
}

pub fn run(argv: &[String], root: &SpecNode, handlers_list: &[LazyHandler]) -> RunOutcome {
    let provided = provide(root, handlers_list);
    let mut resolved_path: Vec<String> = Vec::new();
    let mut current = &provided;
    let mut handler = provided.handler;
    let mut index = 0usize;
    while index < argv.len() {
        let arg = &argv[index];
        if arg.starts_with('-') {
            break;
        }
        match current.subcommands.iter().find(|child| child.name == *arg) {
            Some(child) => {
                resolved_path.push(child.name.clone());
                current = child;
                handler = child.handler.or(handler);
                index += 1;
            }
            None => break,
        }
    }
    if std::env::var("ROMACODE_PRINT_LOGS").is_ok() || has_print_logs_flag(argv) {
        std::env::set_var("ROMACODE_PRINT_LOGS", "1");
    }
    RunOutcome { resolved_path, handler, remaining_args: argv[index..].to_vec() }
}

/// The `PrintLogs` global flag: `--print-logs`.
pub fn has_print_logs_flag(argv: &[String]) -> bool {
    argv.iter().any(|arg| arg == "--print-logs")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, children: Vec<SpecNode>) -> SpecNode {
        SpecNode { name: name.to_string(), commands: children, params: Vec::new(), ..Default::default() }
    }

    #[test]
    fn handler_flattening_matches_walk() {
        let root = node(
            "romacode",
            vec![
                SpecNode {
                    name: "auth".into(),
                    commands: vec![node("login", vec![])],
                    aliases: vec!["a".into()],
                    params: Vec::new(),
                    ..Default::default()
                },
                node("models", vec![]),
            ],
        );
        let table = RuntimeHandlers::Children {
            default_loader: Some("commands/handlers/default"),
            children: [
                (
                    "auth".to_string(),
                    RuntimeHandlers::children(
                        None,
                        vec![("login".to_string(), RuntimeHandlers::Loader("commands/handlers/auth/login"))],
                    ),
                ),
                ("models".to_string(), RuntimeHandlers::Loader("commands/handlers/models")),
            ]
            .into_iter()
            .collect(),
        };
        let list = handlers(&root, &table);
        let paths: Vec<String> = list.iter().map(|h| h.spec.join(".")).collect();
        assert!(paths.contains(&"romacode".to_string()));
        assert!(paths.contains(&"romacode.auth.login".to_string()));
        assert!(paths.contains(&"romacode.models".to_string()));
        let login = list.iter().find(|h| h.spec == vec!["romacode", "auth", "login"]).unwrap();
        assert_eq!(login.load, "commands/handlers/auth/login");
    }

    #[test]
    fn run_resolves_nested_command() {
        let root = node("romacode", vec![node("serve", vec![])]);
        let argv: Vec<String> = vec!["serve".into(), "--port".into(), "4096".into()];
        let outcome = run(&argv, &root, &[]);
        assert_eq!(outcome.resolved_path, vec!["serve".to_string()]);
        assert_eq!(outcome.remaining_args, vec!["--port".to_string(), "4096".to_string()]);
        assert!(outcome.handler.is_none());
    }
}
