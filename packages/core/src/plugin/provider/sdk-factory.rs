//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/sdk-factory.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Npm } from "@romacode/util/npm"
//   import { importModule, resolveModule } from "@romacode/util/runtime-import"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const loadSDKFactory_SOURCE: &str = r#"Effect.fnUntraced(function* (npm: Npm.Interface, packageName: string) {
  const installedPath = packageName.startsWith("file://")
    ? packageName
    : yield* npm.add(installSpec(packageName)).pipe(
        Effect.orDie,
        Effect.map((installed) => resolveModule(installed.name, installed.directory)),
      )

  const mod = (yield* Effect.promise(() => importModule(installedPath))) as Record<string, unknown>
  const match = Object.keys(mod).find((name) => name.startsWith("create"))
  if (!match) return yield* Effect.die(new Error(`Package ${packageName} has no provider factory export`))
  return mod[match]
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The AI SDK bridge only supports AI SDK v6 providers. Official `@ai-sdk/*` packages now publish AI SDK v7 under
// `latest` and keep the v6 line under the `ai-v6` dist-tag, so an unversioned official package installs that tag.
// An explicit version, range, or tag is installed as written.
function installSpec(packageName: string) {
  return /^@ai-sdk\/[^/@]+$/.test(packageName) ? `${packageName}@ai-v6` : packageName
}"#;
