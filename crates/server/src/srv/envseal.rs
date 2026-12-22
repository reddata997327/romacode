//! Envseal: environment values the engine passes to child processes are
//! filtered through this seal (Roma: server/envseal.rs + envseal_linux/
//! other, merged). Roma runs commands through the builtin bash tool, so the
//! seal is the deny-set of variable prefixes never forwarded.

pub const SEALED_PREFIXES: [&str; 4] = ["ROMACODE_PASSWORD", "ARTSEALED_", "AWS_SECRET", "GITHUB_TOKEN"];

/// Seal: drop the sealed variables from an environment list.
pub fn seal<'a>(vars: impl Iterator<Item = &'a String>) -> Vec<String> {
    vars.filter(|v| {
        let name = v.split('=').next().unwrap_or("");
        !SEALED_PREFIXES.iter().any(|p| name.starts_with(p))
    })
    .cloned()
    .collect()
}
