//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/directories.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isAbsolute, join, resolve } from "node:path"
//   import { isDeepStrictEqual } from "node:util"
//   import type { RomacodeClient } from "@romacode/client/effect"
//   import type { Permission } from "@romacode/schema/permission"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import type { Session } from "@romacode/schema/session"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Effect, Option, Schema } from "effect"
//   import { ACPClient } from "./client"
//   import { ACPError } from "./error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const parse_SOURCE: &str = r#"Effect.fnUntraced(function* (cwd: string, directories: readonly string[] = []) {
  yield* parseCwd(cwd)
  const invalid = directories.find((directory) => !isAbsolute(directory) || /[*?]/.test(directory))
  if (invalid !== undefined) return yield* new ACPError.InvalidAdditionalDirectoryError({ directory: invalid })
  const root = FSUtil.resolve(cwd)
  return [...new Set(directories.map((directory) => resolve(FSUtil.windowsPath(directory))))].filter(
    (directory) => FSUtil.resolve(directory) !== root,
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const parseCwd_SOURCE: &str = r#"Effect.fnUntraced(function* (cwd: string) {
  if (!isAbsolute(cwd))
    return yield* new ACPError.InvalidRequestError({ message: `cwd must be an absolute path: ${cwd}`, field: "cwd" })
  return AbsolutePath.make(cwd)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn grant(_directories: Vec<String /* readonly string */>) {
    // if (directories.length === 0) return {}
    //   return { permissions: rules(directories), metadata: { [key]: [...directories] } }
}
pub fn list(_session: String /* Pick<Session.Info */, __metadata__: String) {
    // return [...Option.getOrElse(decodeStored(session.metadata?.[key]), () => [])]
}
pub const activate_SOURCE: &str = r#"Effect.fnUntraced(function* (
  client: RomacodeClient,
  session: Session.Info,
  directories: readonly string[],
) {
  const previous = list(session)
  const owned = rules(previous)
  const current = session.permissions ?? []
  // ACP rules lead so the session's other rules keep precedence for the same paths.
  const permissions = [
    ...rules(directories),
    ...current.filter((rule) => !owned.some((item) => isDeepStrictEqual(item, rule))),
  ]
  const metadata: Session.Metadata = {
    ...Object.fromEntries(Object.entries(session.metadata ?? {}).filter(([name]) => name !== key)),
    ...(directories.length > 0 ? { [key]: [...directories] } : {}),
  }
  const permissionsChanged = !isDeepStrictEqual(permissions, current)
  const metadataChanged = !isDeepStrictEqual(previous, directories)
  if (!permissionsChanged && !metadataChanged) return
  yield* client.session
    .update({
      sessionID: session.id,
      ...(permissionsChanged ? { permissions } : {}),
      ...(metadataChanged ? { metadata } : {}),
    })
    .pipe(Effect.catch(ACPClient.classify))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const key = "romacode.acp.additionalDirectories"
const decodeStored = Schema.decodeUnknownOption(Schema.Array(Schema.String))

// Permission resources treat `*` and `?` as wildcards.




// Tools compare the written path without following symlinks, so both spellings of a root are granted.
function rules(directories: readonly string[]): Permission.Rule[] {
  return [...new Set(directories.flatMap((directory) => [directory, FSUtil.resolve(directory)]))].map((directory) => ({
    action: "external_directory",
    resource: join(directory, "*"),
    effect: "allow",
  }))
}"#;
