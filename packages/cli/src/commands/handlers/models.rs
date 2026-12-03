//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/models.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Romacode } from "@romacode/client"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { Effect } from "effect"
//!   import { EOL } from "node:os"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { ServerConnection } from "../../services/server-connection"
//!   import { waitForPlugins } from "../../services/plugin-startup"
//!
//! The SDK call and server resolution are runtime-bound; the output
//! pipeline (locale sort, newline join, stdout write) is fully implemented.
//! Async Effect in the original.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The default line separator the handler writes with (`node:os` EOL; `\n`
/// on POSIX, `\r\n` on Windows).
pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `response.data.map((model) => `${model.providerID}/${model.id}`)`
/// followed by `toSorted((a, b) => a.localeCompare(b))`.
pub fn format_models(models: &[(String, String)]) -> String {
    let mut ids: Vec<String> = models.iter().map(|(provider, id)| format!("{provider}/{id}")).collect();
    ids.sort_by(|a, b| compare_locale(a, b));
    ids.join(eol())
}

/// JavaScript's default `localeCompare` ordering for this use is a
/// case-insensitive alphabetical compare with ties broken lexically.
fn compare_locale(a: &str, b: &str) -> std::cmp::Ordering {
    let a_lower = a.to_lowercase();
    let b_lower = b.to_lowercase();
    match a_lower.cmp(&b_lower) {
        std::cmp::Ordering::Equal => a.cmp(b),
        other => other,
    }
}

/// The handler body: resolve the server, build the client, wait for plugins,
/// fetch the model list, and print the sorted ids. The client boundary is
/// runtime-bound, so the fetch is expressed as a provider closure.
pub fn run(fetch_models: impl FnOnce() -> Result<Vec<(String, String)>, String>) -> Result<(), String> {
    let models = fetch_models()?;
    let output = format_models(&models);
    if !models.is_empty() {
        print!("{}{}", output, eol());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_sorts_model_ids() {
        let models = vec![
            ("zeta".to_string(), "model".to_string()),
            ("anthropic".to_string(), "claude".to_string()),
        ];
        let out = format_models(&models);
        let first = out.split(eol()).next().unwrap();
        assert_eq!(first, "anthropic/claude");
    }

    #[test]
    fn empty_model_list_writes_nothing() {
        // run() with zero models prints nothing, like the original guard.
        assert_eq!(format_models(&[]), "");
    }
}
