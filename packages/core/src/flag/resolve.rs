//! Rust counterpart of the TypeScript module `romacode/packages/core/src/flag/resolve.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Record } from "effect"
//   import { ConfigFlag } from "@romacode/schema/config/flag"
//   import type { Document, Entry } from "@romacode/schema/config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub enabled: bool,
    pub source: String /* "env" | "config" | "default" */,
}
pub const Overrides_SOURCE: &str = r#"Context.Reference<string | undefined>("@romacode/Flag/Overrides", {
  defaultValue: () => process.env.ROMACODE_FLAGS,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn resolve(_input______readonly_entries__readonly_Entry_____readonly_channel__string___readonly_overrides___string__: String) {
    // const env = new Map(
    //     (input.overrides ?? "")
    //       .split(",")
    //       .map((item) => item.trim())
    //       .filter(Boolean)
    //       .map((item): [string, boolean] => (item.startsWith("-") ? [item.slice(1), false] : [item, true])),
    //   )
    //   const all = env.get(ConfigFlag.wildcard) === true
    //   const experimental = input.entries.findLast(
    //     (entry): entry is Document => entry.type === "document" && entry.info.experimental !== undefined,
    //   )?.info.experimental
    //   const allFlags =
    //     input.entries.findLast(
    //       (entry): entry is Document => entry.type === "document" && entry.info.experimental?.all_flags !== undefined,
    //     )?.info.experimental?.all_flags === true
    //   return Record.map(ConfigFlag.registry, (_, key): State => {
    //     if (ConfigFlag.localOnly.has(key) && !onByDefault(input.channel)) return { enabled: false, source: "default" }
    //     const optInOnly = ConfigFlag.optInOnly.has(key)
    //     const override = env.get(key) ?? (all && !optInOnly ? true : undefined)
    //     const configured = experimental?.[key] ?? (allFlags && !optInOnly ? true : undefined)
    //     const [enabled, source]: [boolean, State["source"]] =
    //       override !== undefined
    //         ? [override, "env"]
    //         : configured !== undefined
    //           ? [configured, "config"]
    //           : [!optInOnly && onByDefault(input.channel), "default"]
    //     return { enabled, source }
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * `ROMACODE_FLAGS`, a comma-separated list such as `artifacts,-media_blob`; a leading `-` turns a flag off, and
 * `all` enables all flags except opt-in-only flags and any disabled in the same list, as in `all,-media_blob`.
 */
// Any other channel, such as a release or a branch preview build, keeps flags off so none turns on by accident.
const onByDefault = (channel: string) => channel === "local" || channel === "dev"

/**
 * Resolves every flag: `ROMACODE_FLAGS` (`key` or `-key`, then `all`), then `experimental.<key>` from the highest-priority
 * document that sets `experimental` (the same document every other `experimental` setting reads), then `all_flags: true`
 * from the highest-priority document that sets `all_flags`, so a global switch survives a project's own `experimental`
 * block, then on for local and dev builds. `all_flags: false` falls through rather than turning flags off.
 * Opt-in-only flags skip both wildcards and default to off on every channel. Local-only flags are off outside local and
 * dev builds, whatever the environment or config say.
 * A remote kill switch belongs above `ROMACODE_FLAGS` here.
 */"#;
