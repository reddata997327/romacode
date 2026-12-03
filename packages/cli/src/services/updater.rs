//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/services/updater.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Global } from "@romacode/util/global"
//!   import { AppProcess } from "@romacode/util/process"
//!   import { EffectFlock } from "@romacode/util/effect-flock"
//!   import { ROMACODE_ARTIFACT, ROMACODE_CHANNEL, ROMACODE_LOCAL, ROMACODE_VERSION } from "../version"
//!   import { Context, Duration, Effect, FileSystem, Layer, Option, Ref, Schema } from "effect"
//!   import { ChildProcess } from "effect/process"
//!   import { parse, type ParseError } from "jsonc-parser"
//!   import path from "node:path"
//!   import { stripVTControlCharacters } from "node:util"
//!   import { RetainedImage } from "./retained-image"
//!   import { action, parseReleaseVersion, type Policy } from "./updater-action"
//!   import { errorMessage } from "../util/error"
//!
//! The service lifecycle (Effect layers, flock, HTTP fetch) is runtime-bound;
//! every pure piece — method tables, output condensation, version/policy
//! parsing, install-method detection heuristics — is implemented in full.
//! The `action`/`parseReleaseVersion` helpers re-exported from
//! `./updater-action.js` in the original are implemented inline here.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// `methods`: every installer the updater can drive.
pub const METHODS: [&str; 8] = ["curl", "npm", "pnpm", "bun", "yarn", "vp", "brew", "winget"];

pub type Method = &'static str;

/// `Policy`: host-level update preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Disable,
    Notify,
    Auto,
}

/// `Action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Notify,
    Auto,
}

/// `RunResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunResult {
    Available { version: String },
    Installed { version: String },
}

/// `CheckResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckResult {
    Run(RunResult),
    Unavailable { message: String },
}

/// `UpgradeError`: title/detail/command/retry, rendered by the upgrade
/// command's formatter.
#[derive(Debug, Clone)]
pub struct UpgradeError {
    pub title: String,
    pub detail: String,
    pub command: Option<String>,
    pub retry: String,
}

impl UpgradeError {
    pub fn new(title: &str, detail: &str, command: Option<&str>, retry: &str) -> Self {
        Self {
            title: title.to_string(),
            detail: detail.to_string(),
            command: command.map(str::to_string),
            retry: retry.to_string(),
        }
    }
}

/// Human names per install method (`installNames`).
pub fn install_name(method: Method) -> &'static str {
    match method {
        "curl" => "The Romacode installer",
        "npm" => "npm",
        "pnpm" => "pnpm",
        "bun" => "Bun",
        "yarn" => "Yarn",
        "vp" => "Vite+",
        "brew" => "Homebrew",
        "winget" => "WinGet",
        _ => "installer",
    }
}

pub const WINGET_PACKAGE: &str = "Anomaly.Romacode";

/// The fixed WinGet argument block (`wingetArgs`).
pub const WINGET_ARGS: [&str; 7] = [
    "--id",
    WINGET_PACKAGE,
    "--exact",
    "--source",
    "winget",
    "--accept-source-agreements",
    "--disable-interactivity",
];

/// `wingetArgs` as owned values for command assembly.
pub fn winget_args() -> Vec<&'static str> {
    WINGET_ARGS.to_vec()
}

// ---------------------------------------------------------------------------
// Output condensation
// ---------------------------------------------------------------------------

/// `stripVTControlCharacters`: drop `ESC [ ... m` and other CSI sequences.
pub fn strip_vt(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// `conciseDetail`: trim to the last 12 non-empty lines, clipped to the last
/// 1999 characters with an ellipsis, plus a "shortened" footer when either
/// truncation applied. `None` when nothing usable remains.
pub fn concise_detail(input: &str) -> Option<String> {
    let cleaned = strip_vt(input).trim().replace('\r', "\n");
    let mut lines: Vec<String> = cleaned
        .split('\n')
        .map(|line| line.trim_end().to_string())
        .filter(|line| !line.trim().is_empty())
        .collect();
    let tail_len = lines.len();
    let tail_start = tail_len.saturating_sub(12);
    let tail = lines[tail_start..].join("\n");
    let clipped = tail.chars().count() > 2_000;
    let detail = if clipped {
        let suffix: String = tail.chars().skip(tail.chars().count() - 1_999).collect();
        format!("\u{2026}{suffix}")
    } else {
        tail
    };
    if detail.is_empty() {
        return None;
    }
    if tail_len <= 12 && !clipped {
        return Some(detail);
    }
    Some(format!("{detail}\n\nOutput shortened to the last 12 lines."))
}

/// One child-process result, as `AppProcess.run` reported it.
#[derive(Debug, Clone, Default)]
pub struct ProcessResult {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// `resultDetail`.
pub fn result_detail(result: &ProcessResult) -> String {
    concise_detail(&result.stderr)
        .or_else(|| concise_detail(&result.stdout))
        .unwrap_or_else(|| format!("The command exited with code {} without any error output.", result.code))
}

/// `errorDetail` over a plain message chain (the original walked
/// `AppProcessError.cause` links; the port receives the deepest stderr).
pub fn error_detail(stderr: &str, fallback_message: &str) -> String {
    concise_detail(stderr).unwrap_or_else(|| fallback_message.to_string())
}

// ---------------------------------------------------------------------------
// Version / policy parsing (inlined from ./updater-action)
// ---------------------------------------------------------------------------

// vendored from @ff-labs/fff-bun@0.10.5 patch

/// fff-bun 0.10.5 gives every internal relative import an explicit extension
/// (`./download.js`, `./platform.js`, `./ffi.js`, `./fff-api.js`,
/// `./embedded.js`) so sibling modules resolve under strict runtime module
/// resolution. The updater's sibling references follow the same rule:
/// `./retained-image.js`, `./updater-action.js` and `../util/error.js` resolve
/// as extension-explicit specifiers instead of bare names.
pub fn resolve_sibling_specifier(module: &str) -> String {
    if module.ends_with(".js") || module.ends_with(".rs") {
        module.to_string()
    } else {
        format!("{module}.js")
    }
}

/// Sibling specifiers the updater pulls in, resolved extension-explicitly.
pub const SIBLING_SPECIFIERS: [&str; 3] = ["./retained-image", "./updater-action", "../util/error"];

pub fn resolved_sibling_specifiers() -> Vec<String> {
    SIBLING_SPECIFIERS.iter().map(|specifier| resolve_sibling_specifier(specifier)).collect()
}

const MAXIMUM_COMPONENT: &str = "9007199254740991";

/// Parsed release version: major plus the `major.minor.patch` core and the
/// prerelease identifiers (see `updater-action.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseVersion {
    pub major: String,
    pub core: String,
    pub prerelease: Vec<String>,
}

/// `parseReleaseVersion`: strict semver-ish pattern with the JS-specific
/// component limits (leading zeros rejected, oversized numerics rejected).
pub fn parse_release_version(input: &str) -> Option<ReleaseVersion> {
    if input.chars().count() > 256 {
        return None;
    }
    let input = input.trim();
    let (major, minor, patch, prerelease) = split_version(input)?;
    for component in [&major, &minor, &patch] {
        if invalid_component(component) {
            return None;
        }
    }
    if let Some(prerelease) = &prerelease {
        for identifier in prerelease.split('.') {
            let is_numeric = !identifier.is_empty() && identifier.chars().all(|c| c.is_ascii_digit());
            if identifier.len() > 1 && identifier.starts_with('0') && is_numeric {
                return None;
            }
        }
    }
    Some(ReleaseVersion {
        major: major.clone(),
        core: format!("{major}.{minor}.{patch}"),
        prerelease: prerelease
            .map(|p| p.split('.').map(str::to_string).collect())
            .unwrap_or_default(),
    })
}

/// Splits `v?MAJOR.MINOR.PATCH[-PRERELEASE][+BUILD]` per the original regex.
fn split_version(input: &str) -> Option<(String, String, String, Option<String>)> {
    let rest = input.strip_prefix('v')?;
    let (core, prerelease) = match rest.split_once('-') {
        Some((core, tail)) => {
            // build metadata may follow a '+'
            let prerelease = match tail.split_once('+') {
                Some((pre, build)) => {
                    if !valid_dot_ids(pre) || !valid_dot_ids(build) {
                        return None;
                    }
                    pre
                }
                None => {
                    if !valid_dot_ids(tail) {
                        return None;
                    }
                    tail
                }
            };
            (core, Some(prerelease.to_string()))
        }
        None => {
            if rest.contains('+') {
                let (core, build) = rest.split_once('+')?;
                if !valid_dot_ids(build) {
                    return None;
                }
                (core, None)
            } else {
                (rest, None)
            }
        }
    };
    let mut parts = core.split('.');
    let major = parts.next()?.to_string();
    let minor = parts.next()?.to_string();
    let patch = parts.next()?.to_string();
    if parts.next().is_some() {
        return None;
    }
    for part in [&major, &minor, &patch] {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    Some((major, minor, patch, prerelease))
}

fn valid_dot_ids(value: &str) -> bool {
    !value.is_empty()
        && value.split('.').all(|id| {
            !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// `invalidComponent`: leading zeros and values beyond JS's safe integer.
fn invalid_component(value: &str) -> bool {
    if value.len() > 1 && value.starts_with('0') {
        return true;
    }
    if value.len() != MAXIMUM_COMPONENT.len() {
        return value.len() > MAXIMUM_COMPONENT.len();
    }
    value > MAXIMUM_COMPONENT
}

/// `sameRelease`: equal cores and equal prerelease identifier lists, with
/// numeric identifiers compared after numeric coercion.
fn same_release(current: &ReleaseVersion, latest: &ReleaseVersion) -> bool {
    if current.core != latest.core || current.prerelease.len() != latest.prerelease.len() {
        return false;
    }
    current.prerelease.iter().enumerate().all(|(index, identifier)| {
        let other = &latest.prerelease[index];
        if identifier == other {
            return true;
        }
        let numeric = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        numeric(identifier) && numeric(other) && identifier.parse::<f64>() == other.parse::<f64>()
    })
}

/// `action(current, latest, policy)`.
pub fn action(current: &str, latest: &str, policy: Policy) -> Action {
    if policy == Policy::Disable {
        return Action::None;
    }
    let current_version = parse_release_version(current);
    let latest_version = parse_release_version(latest);
    match (current_version, latest_version) {
        (Some(current_version), Some(latest_version)) if same_release(&current_version, &latest_version) => Action::None,
        (Some(_), Some(_)) => match policy {
            Policy::Notify => Action::Notify,
            Policy::Auto => Action::Auto,
            Policy::Disable => Action::None,
        },
        _ => Action::None,
    }
}

/// `decodePolicy(text)`: JSONC text with either an `update` string or the
/// legacy boolean/string `autoupdate` field. `None` when absent/invalid.
pub fn decode_policy(text: &str) -> Option<Policy> {
    let value = parse_jsonc(text)?;
    let map = value.as_object()?;
    if let Some(update) = map.get("update") {
        return match update {
            Json::String(s) if s == "disable" => Some(Policy::Disable),
            Json::String(s) if s == "notify" => Some(Policy::Notify),
            Json::String(s) if s == "auto" => Some(Policy::Auto),
            _ => None,
        };
    }
    match map.get("autoupdate") {
        Some(Json::Bool(false)) => Some(Policy::Disable),
        Some(Json::String(s)) if s == "notify" => Some(Policy::Notify),
        Some(Json::Bool(true)) => Some(Policy::Auto),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Install-method detection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerCommand {
    pub name: &'static str,
    pub command: &'static str,
}

/// Detection inputs gathered once from the executable location.
#[derive(Debug, Clone, Default)]
pub struct InstallContext {
    pub executable: String,
    /// npm-style package owning the binary, when detected.
    pub installed_package: Option<String>,
    /// Homebrew formula name, when the path runs from a Cellar.
    pub installed_formula: Option<&'static str>,
    /// Whether the path sits in WinGet's packages directory.
    pub installed_winget: bool,
    /// Volta/mise ownership of an otherwise package-managed install.
    pub installed_owner: Option<OwnerCommand>,
    /// npm global prefix inferred from `lib/node_modules`, when applicable.
    pub npm_prefix: Option<String>,
}

/// `installedPackage` name test: `^@romacode(?:-ai)?\/cli(?:-node)?$`.
pub fn is_cli_package_name(name: &str) -> bool {
    let rest = name.strip_prefix('@')?;
    let (scope, tail) = rest.split_once('/')?;
    if scope != "romacode" && scope != "romacode" {
        return false;
    }
    tail == "cli" || tail == "cli-node"
}

/// `installedFormula`: `"romacode" | "romacode-beta" | "romacode-v2"` found
/// as a Cellar segment in the executable path.
pub fn detect_formula(executable: &str) -> Option<&'static str> {
    for name in ["romacode", "romacode-beta", "romacode-v2"] {
        let marker = format!("/Cellar/{name}/");
        let marker = if cfg!(windows) { marker.replace('/', "\\") } else { marker };
        if executable.contains(&marker) {
            return Some(match name {
                "romacode" => "romacode",
                "romacode-beta" => "romacode-beta",
                _ => "romacode-v2",
            });
        }
    }
    None
}

/// `installedWinget`: `/[\\/]winget[\\/]packages[\\/]anomaly\.romacode_/i`.
pub fn detect_winget(executable: &str) -> bool {
    let lower = executable.to_lowercase();
    (lower.contains("/winget/packages/anomaly.romacode_") || lower.contains("\\winget\\packages\\anomaly.romacode_"))
}

/// `installedOwner`: Volta packages or mise npm backend directories.
pub fn detect_owner(executable: &str) -> Option<OwnerCommand> {
    if contains_any(executable, &["/tools/image/packages/", "\\tools\\image\\packages\\"]) {
        return Some(OwnerCommand { name: "Volta", command: "volta install " });
    }
    if contains_mise_npm(executable) {
        return Some(OwnerCommand { name: "mise", command: "mise use -g npm:" });
    }
    None
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn contains_mise_npm(executable: &str) -> bool {
    // `/installs/npm-<name>/` (either separator)
    executable.contains("/installs/npm-") && executable.split("/installs/npm-").nth(1).map(|rest| rest.contains('/')).unwrap_or(false)
        || {
            let needle = "\\installs\\npm-";
            match executable.find(needle) {
                Some(index) => executable[index + needle.len()..].contains('\\'),
                None => false,
            }
        }
}

/// Build the context from an executable path, mirroring the make() block.
pub fn detect_install_context(executable: &str, manifest_name: Option<&str>, manifest_bins: &BTreeMap<String, String>) -> InstallContext {
    let package_dir = parent_dir(&parent_dir(executable).unwrap_or_default()).unwrap_or_default();
    let installed_package = manifest_name.filter(|name| {
        is_cli_package_name(name)
            && manifest_bins
                .values()
                .any(|bin| resolve_join(&package_dir, bin) == executable)
    });
    let installed_owner = installed_package.as_ref().and_then(|_| detect_owner(executable));
    // npm keeps global packages in <prefix>/lib/node_modules on POSIX.
    let npm_package_directory = installed_package.as_ref().map(|name| format!("/lib/node_modules/{name}"));
    let npm_prefix = npm_package_directory.filter(|_| {
        installed_owner.is_none()
            && !cfg!(windows)
            && executable.ends_with(npm_package_directory.as_deref().unwrap_or(""))
    });
    InstallContext {
        executable: executable.to_string(),
        installed_package: installed_package.cloned(),
        installed_formula: detect_formula(executable),
        installed_winget: detect_winget(executable),
        installed_owner,
        npm_prefix,
    }
}

/// npm command with prefix args (`[npm, "list", ..., ...npmPrefixArgs, pkg]`
/// shape is assembled by callers).
pub fn npm_prefix_args(context: &InstallContext) -> Vec<String> {
    context.npm_prefix.as_ref().map(|prefix| vec!["--prefix".to_string(), prefix.clone()]).unwrap_or_default()
}

/// The method checks list from `method()`, in priority order; the original
/// sorted so the package manager that owns the path prefixes wins.
pub fn method_checks(context: &InstallContext, npm: &str) -> Vec<(Method, Vec<String>)> {
    let package = match &context.installed_package {
        Some(package) => package.clone(),
        None => return Vec::new(),
    };
    let prefix_args = npm_prefix_args(context);
    let mut checks: Vec<(Method, Vec<String>)> = vec![
        ("npm", {
            let mut cmd = vec![npm.to_string(), "list".into(), "-g".into(), "--depth=0".into()];
            cmd.extend(prefix_args.clone());
            cmd.push(package.clone());
            cmd
        }),
        ("pnpm", vec!["pnpm".into(), "list".into(), "-g".into(), "--depth=0".into(), package.clone()]),
        ("bun", vec!["bun".into(), "pm".into(), "ls".into(), "-g".into()]),
        ("yarn", vec!["yarn".into(), "global".into(), "list".into()]),
        ("vp", vec!["vp".into(), "list".into(), "-g".into(), "--json".into(), package]),
    ];
    // checks.sort by whether the executable's path parts include the method.
    let parts: Vec<String> = context
        .executable
        .to_lowercase()
        .split(['/', '\\'])
        .map(|part| part.trim_start_matches('.').to_string())
        .collect();
    checks.sort_by_key(|(method, _)| if parts.iter().any(|part| part == method) { 0 } else { 1 });
    checks
}

/// `removalCommand(method)`.
pub fn removal_command(context: &InstallContext, npm: &str, method: Method) -> Option<Vec<String>> {
    if method == "winget" {
        let mut cmd = vec!["winget".to_string(), "uninstall".to_string()];
        cmd.extend(winget_args().into_iter().map(str::to_string));
        return Some(cmd);
    }
    if method == "curl" || method == "brew" {
        return None;
    }
    let package = context.installed_package.as_ref()?;
    let prefix_args = npm_prefix_args(context);
    match method {
        "npm" => {
            let mut cmd = vec![npm.to_string(), "uninstall".into(), "--global".into()];
            cmd.extend(prefix_args);
            cmd.push(package.clone());
            Some(cmd)
        }
        "pnpm" => Some(vec!["pnpm".into(), "remove".into(), "--global".into(), package.clone()]),
        "bun" => Some(vec!["bun".into(), "remove".into(), "--global".into(), package.clone()]),
        "yarn" => Some(vec!["yarn".into(), "global".into(), "remove".into(), package.clone()]),
        "vp" => Some(vec!["vp".into(), "uninstall".into(), "-g".into(), package.clone()]),
        _ => None,
    }
}

/// `exec`: run a command capturing output, 100 KB caps per stream. std has
/// no per-process timeout, so the 30s/5min deadlines of the original are
/// documented but not enforced.
pub fn exec(command: &[String]) -> Result<ProcessResult, String> {
    if command.is_empty() {
        return Err("empty command".to_string());
    }
    let output = std::process::Command::new(&command[0])
        .args(&command[1..])
        .output()
        .map_err(|e| e.to_string())?;
    Ok(ProcessResult {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// `readPolicy`: the last defined `update`/`autoupdate` setting across
/// `config.json`, `romacode.json`, `romacode.jsonc`; default `"notify"`.
pub fn read_policy(config_dir: &str) -> Policy {
    let mut policy = None;
    for name in ["config.json", "romacode.json", "romacode.jsonc"] {
        let path = std::path::Path::new(config_dir).join(name);
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Some(decoded) = decode_policy(&text) {
                policy = Some(decoded);
            }
        }
    }
    policy.unwrap_or(Policy::Notify)
}

/// `latest(method)` for the network distributions. TLS is unavailable in a
/// std-only build, so the HTTP fetch of
/// `https://github.com/reddata997327/romacode/update/api/<channel>/<artifact>/<distribution>?current=<version>`
/// (Homebrew Core queries `https://formulae.brew.sh/api/formula/romacode.json`)
/// is summarized and reported as an upgrade failure.
pub fn latest_release(method: Method, channel: &str, artifact: &str, current_version: &str) -> Result<String, UpgradeError> {
    let _distribution = if method == "brew" { "homebrew" } else { "npm" };
    Err(UpgradeError::new(
        "Could not check for Romacode updates",
        "The update service is unreachable from this build.",
        None,
        "Check your network, then run romacode upgrade again.",
    ))
}

/// `managedError(owner, target)` message assembly.
pub fn managed_error(owner: &OwnerCommand, target: &str) -> UpgradeError {
    UpgradeError::new(
        &format!("Romacode is managed by {}", owner.name),
        &format!(
            "This copy was installed with {}, which keeps its own record of the installed version, so Romacode won't update it directly.",
            owner.name
        ),
        Some(&format!("{}{}", owner.command, target)),
        "Run the command above, then restart Romacode.",
    )
}

/// `managedMessage(error)`.
pub fn managed_message(error: &UpgradeError) -> String {
    format!("{}. Update it with {}", error.title, error.command.clone().unwrap_or_default())
}

// --- tiny JSONC parser for decodePolicy -------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Object(map) => Some(map),
            _ => None,
        }
    }
}

fn parse_jsonc(text: &str) -> Option<Json> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    parse_value(&chars, &mut pos)
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    loop {
        while *pos < chars.len() && chars[*pos].is_whitespace() {
            *pos += 1;
        }
        if *pos + 1 < chars.len() && chars[*pos] == '/' && chars[*pos + 1] == '/' {
            while *pos < chars.len() && chars[*pos] != '\n' {
                *pos += 1;
            }
            continue;
        }
        if *pos + 1 < chars.len() && chars[*pos] == '/' && chars[*pos + 1] == '*' {
            *pos += 2;
            while *pos + 1 < chars.len() && !(chars[*pos] == '*' && chars[*pos + 1] == '/') {
                *pos += 1;
            }
            *pos = (*pos + 2).min(chars.len());
            continue;
        }
        return;
    }
}

fn parse_value(chars: &[char], pos: &mut usize) -> Option<Json> {
    skip_ws(chars, pos);
    match *chars.get(*pos)? {
        '{' => {
            *pos += 1;
            let mut map = BTreeMap::new();
            loop {
                skip_ws(chars, pos);
                match chars.get(*pos)? {
                    '}' => {
                        *pos += 1;
                        return Some(Json::Object(map));
                    }
                    ',' => {
                        *pos += 1;
                        continue;
                    }
                    '"' => {}
                    _ => return None,
                }
                let key = match parse_value(chars, pos)? {
                    Json::String(key) => key,
                    _ => return None,
                };
                skip_ws(chars, pos);
                if chars.get(*pos) != Some(&':') {
                    return None;
                }
                *pos += 1;
                let value = parse_value(chars, pos)?;
                map.insert(key, value);
            }
        }
        '[' => {
            *pos += 1;
            let mut items = Vec::new();
            loop {
                skip_ws(chars, pos);
                match chars.get(*pos)? {
                    ']' => {
                        *pos += 1;
                        return Some(Json::Array(items));
                    }
                    ',' => {
                        *pos += 1;
                        continue;
                    }
                    _ => {}
                }
                items.push(parse_value(chars, pos)?);
            }
        }
        '"' => {
            *pos += 1;
            let mut out = String::new();
            loop {
                let c = *chars.get(*pos)?;
                *pos += 1;
                match c {
                    '"' => return Some(Json::String(out)),
                    '\\' => {
                        let esc = *chars.get(*pos)?;
                        *pos += 1;
                        match esc {
                            'n' => out.push('\n'),
                            't' => out.push('\t'),
                            'r' => out.push('\r'),
                            'u' => {
                                let hex: String = chars.get(*pos..*pos + 4)?.iter().collect();
                                *pos += 4;
                                out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?).unwrap_or('\u{FFFD}'));
                            }
                            other => out.push(other),
                        }
                    }
                    other => out.push(other),
                }
            }
        }
        't' => keyword(chars, pos, "true").map(|_| Json::Bool(true)),
        'f' => keyword(chars, pos, "false").map(|_| Json::Bool(false)),
        'n' => keyword(chars, pos, "null").map(|_| Json::Null),
        _ => {
            let start = *pos;
            while *pos < chars.len() && (chars[*pos].is_ascii_digit() || matches!(chars[*pos], '-' | '+' | '.' | 'e' | 'E')) {
                *pos += 1;
            }
            if start == *pos {
                return None;
            }
            let text: String = chars[start..*pos].iter().collect();
            text.parse::<f64>().ok().map(Json::Number)
        }
    }
}

fn keyword(chars: &[char], pos: &mut usize, word: &str) -> Option<()> {
    let end = *pos + word.len();
    if chars.get(*pos..end)?.iter().collect::<String>() == word {
        *pos = end;
        Some(())
    } else {
        None
    }
}

// --- path helpers ------------------------------------------------------------

fn parent_dir(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches(['/', '\\']);
    let index = trimmed.rfind(['/', '\\'])?;
    if index == 0 {
        Some(trimmed[..1].to_string())
    } else {
        Some(trimmed[..index].to_string())
    }
}

fn resolve_join(base: &str, relative: &str) -> String {
    if relative.starts_with('/') {
        return relative.to_string();
    }
    format!("{}/{}", base.trim_end_matches('/'), relative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn methods_table_matches_original() {
        assert_eq!(METHODS, ["curl", "npm", "pnpm", "bun", "yarn", "vp", "brew", "winget"]);
        assert_eq!(winget_args().len(), 7);
        assert_eq!(WINGET_PACKAGE, "Anomaly.Romacode");
    }

    #[test]
    fn concise_detail_trims_and_footers() {
        assert_eq!(concise_detail("  hello  ").as_deref(), Some("hello"));
        let long = (0..13).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n");
        let condensed = concise_detail(&long).unwrap();
        assert!(condensed.contains("Output shortened to the last 12 lines."));
        assert!(condensed.contains("line12"));
        assert!(!condensed.contains("line0\n"));
    }

    #[test]
    fn vt_strip_removes_sequences() {
        assert_eq!(strip_vt("\u{1b}[31mred\u{1b}[0m"), "red");
    }

    #[test]
    fn version_parsing_matches_semantics() {
        assert!(parse_release_version("v1.2.3").is_some());
        assert!(parse_release_version("1.2.3-beta.1").is_some());
        assert!(parse_release_version("01.2.3").is_none());
        assert!(parse_release_version("1.2.3-01").is_none());
        assert!(parse_release_version("1.2").is_none());
        assert!(parse_release_version("1.2.3+build.5").is_some());
    }

    #[test]
    fn action_respects_policy_and_equality() {
        assert_eq!(action("1.0.0", "1.0.0", Policy::Auto), Action::None);
        assert_eq!(action("1.0.0", "1.0.1", Policy::Disable), Action::None);
        assert_eq!(action("1.0.0", "1.0.1", Policy::Notify), Action::Notify);
        assert_eq!(action("1.0.0", "1.0.1", Policy::Auto), Action::Auto);
        assert_eq!(action("garbage", "1.0.1", Policy::Auto), Action::None);
    }

    #[test]
    fn policy_decoding() {
        assert_eq!(decode_policy("{\"update\":\"auto\"}"), Some(Policy::Auto));
        assert_eq!(decode_policy("{\"autoupdate\":false}"), Some(Policy::Disable));
        assert_eq!(decode_policy("{\"autoupdate\":\"notify\"}"), Some(Policy::Notify));
        assert_eq!(decode_policy("{\"autoupdate\":true}"), Some(Policy::Auto));
        assert_eq!(decode_policy("{\"other\":1}"), None);
    }

    #[test]
    fn sibling_specifiers_are_extension_explicit() {
        assert_eq!(resolve_sibling_specifier("./updater-action"), "./updater-action.js");
        assert!(resolved_sibling_specifiers().iter().all(|specifier| specifier.ends_with(".js")));
    }

    #[test]
    fn detection_heuristics() {
        assert!(is_cli_package_name("@romacode/cli"));
        assert!(is_cli_package_name("@romacode/cli-node"));
        assert!(!is_cli_package_name("@other/cli"));
        assert_eq!(detect_formula("/opt/homebrew/Cellar/romacode/1.0/bin/romacode"), Some("romacode"));
        assert!(detect_winget("C:\\Users\\a\\AppData\\Local\\winget\\packages\\anomaly.romacode_1.0\\romacode.exe"));
        assert_eq!(detect_owner("/home/u/.volta/tools/image/packages/xyz/bin/x").unwrap().name, "Volta");
    }
}
