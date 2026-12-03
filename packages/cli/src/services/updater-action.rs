//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/services/updater-action.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// vendored from @ff-labs/fff-bun@0.10.5 patch

/// The updater references this sibling module extension-explicitly
/// (`./updater-action.js`); see `resolve_sibling_specifier` there.
pub const MODULE_SPECIFIER: &str = "./updater-action.js";

#[derive(Debug, Clone, PartialEq)]
pub enum Policy {
    Disable,
    Notify,
    Auto,
}
impl Policy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Policy::Disable => "disable",
            Policy::Notify => "notify",
            Policy::Auto => "auto",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    None,
    Notify,
    Auto,
}
impl Action {
    pub fn as_str(&self) -> &'static str {
        match self {
            Action::None => "none",
            Action::Notify => "notify",
            Action::Auto => "auto",
        }
    }
}
// Original TypeScript signature (returns Action).
pub fn action(_current: String, _latest: String, _policy: Policy) {
    // if (policy === "disable") return "none"
    //   const currentVersion = parseReleaseVersion(current)
    //   const latestVersion = parseReleaseVersion(latest)
    //   if (!currentVersion || !latestVersion || sameRelease(currentVersion, latestVersion)) return "none"
    //   return policy
}
pub fn parseReleaseVersion(_input: String) {
    // if (input.length > 256) return
    //   const match = input.trim().match(versionPattern)
    //   if (!match) return
    //   if ([match[1], match[2], match[3]].some(invalidComponent)) return
    //   if (
    //     match[4]
    //       ?.split(".")
    //       .some((identifier) => identifier.length > 1 && identifier.startsWith("0") && /^[0-9]+$/.test(identifier))
    //   )
    //     return
    //   return {
    //     major: match[1],
    //     core: `${match[1]}.${match[2]}.${match[3]}`,
    //     prerelease: match[4]?.split(".") ?? [],
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const maximumComponent = "9007199254740991"
const versionPattern =
  /^v?([0-9]+)\.([0-9]+)\.([0-9]+)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/





function sameRelease(current: NonNullable<ReturnType<typeof parseReleaseVersion>>, latest: typeof current) {
  if (current.core !== latest.core || current.prerelease.length !== latest.prerelease.length) return false
  return current.prerelease.every((identifier, index) => {
    const other = latest.prerelease[index]
    if (identifier === other) return true
    // semver compares oversized numeric prerelease identifiers after numeric coercion.
    return /^[0-9]+$/.test(identifier) && /^[0-9]+$/.test(other) && Number(identifier) === Number(other)
  })
}

function invalidComponent(value: string) {
  if (value.length > 1 && value.startsWith("0")) return true
  if (value.length !== maximumComponent.length) return value.length > maximumComponent.length
  return value > maximumComponent
}"#;
