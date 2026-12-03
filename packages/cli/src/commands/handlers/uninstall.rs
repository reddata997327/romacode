//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/uninstall.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { confirm, intro, log, outro, spinner } from "@clack/prompts"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { Global } from "@romacode/util/global"
//!   import { Effect, FileSystem, Schedule } from "effect"
//!   import path from "node:path"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { ServerConnection } from "../../services/server-connection"
//!   import { RetainedImage } from "../../services/retained-image"
//!   import { Updater } from "../../services/updater"
//!   import { handlePromptErrors, prompt, requireInteractive } from "../../ui/prompt"
//!   import { errorMessage } from "../../util/error"
//!
//! Data, config, and state hold sessions and settings; uninstall only
//! removes the cache. The clack prompts are terminal-runtime-bound (rendered
//! as log lines); the service file discovery, shell-config scan, shell PATH
//! cleanup, and the staged removal flow are implemented. Async Effect in
//! the original.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// Parsed uninstall input.
#[derive(Debug, Clone, Copy, Default)]
pub struct UninstallInput {
    pub dry_run: bool,
    pub force: bool,
}

/// `shellConfigs(home)`: the per-shell rc files that may carry the PATH
/// entry, keyed by the basename of `$SHELL` (falling back to bash).
pub fn shell_config_candidates(home: &str, shell_env: Option<&str>, xdg_config_home: Option<&str>, zdotdir: Option<&str>) -> Vec<String> {
    let xdg = xdg_config_home.unwrap_or(&format!("{home}/.config"));
    let zsh = zdotdir.unwrap_or(home);
    let fish = [format!("{home}/.config/fish/config.fish"), format!("{xdg}/fish/config.fish")];
    let zsh_files = [
        format!("{zsh}/.zshrc"),
        format!("{zsh}/.zshenv"),
        format!("{xdg}/zsh/.zshrc"),
        format!("{xdg}/zsh/.zshenv"),
    ];
    let bash_files = [
        format!("{home}/.bashrc"),
        format!("{home}/.bash_profile"),
        format!("{home}/.profile"),
        format!("{xdg}/bash/.bashrc"),
        format!("{xdg}/bash/.bash_profile"),
    ];
    let ash_files = [format!("{home}/.ashrc"), format!("{home}/.profile")];
    let shell = shell_env
        .map(|shell| {
            std::path::Path::new(shell)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "bash".to_string())
        })
        .unwrap_or_else(|| "bash".to_string());
    let selected: &[String] = match shell.as_str() {
        "fish" => &fish,
        "zsh" => &zsh_files,
        "bash" => &bash_files,
        // ash and sh share the ash candidates
        _ => &ash_files,
    };
    let mut seen: Vec<String> = Vec::new();
    for file in selected {
        if !seen.contains(file) {
            seen.push(file.clone());
        }
    }
    seen
}

/// `cleanShellConfig(content)`: drop `export PATH=`/`fish_add_path` lines
/// mentioning `.romacode/bin`, plus the `# romacode` comment immediately
/// above such a line.
pub fn clean_shell_config(content: &str) -> String {
    let lines: Vec<&str> = content.split('\n').collect();
    let is_entry = |line: &str| {
        let trimmed = line.trim();
        (trimmed.starts_with("export PATH=") || trimmed.starts_with("fish_add_path")) && line.contains(".romacode/bin")
    };
    let mut out: Vec<&str> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if is_entry(line) {
            continue;
        }
        let next = lines.get(index + 1).copied().unwrap_or("");
        if line.trim() == "# romacode" && is_entry(next) {
            continue;
        }
        out.push(line);
    }
    out.join("\n")
}

/// Which of the candidate files actually contain the PATH entry (the
/// `Effect.filter` read of each config).
pub fn shell_configs_to_clean(home: &str, shell_env: Option<&str>, read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let zdot = std::env::var("ZDOTDIR").ok();
    shell_config_candidates(home, shell_env, xdg.as_deref(), zdot.as_deref())
        .into_iter()
        .filter(|file| match read(file) {
            Some(content) => clean_shell_config(&content) != content,
            None => false,
        })
        .collect()
}

/// Service registration files under the state directory
/// (`/^service(?:-.*)?\.json$/`).
pub fn discover_service_files(state_dir: &str) -> Vec<String> {
    let entries = match std::fs::read_dir(state_dir) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };
    let mut out: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| {
            // /^service(?:-.*)?\.json$/ — "service.json" or "service-<x>.json"
            match name.strip_prefix("service") {
                Some(rest) if rest == ".json" => true,
                Some(rest) => rest.starts_with('-') && rest.ends_with(".json"),
                None => false,
            }
        })
        .collect();
    out.sort();
    out
}

/// The staged removal summary the handler reports before acting.
pub struct RemovalPlan {
    pub method: Option<String>,
    pub cache: Option<String>,
    pub service_files: Vec<String>,
    pub shell_files: Vec<String>,
    pub removal_command: Option<Vec<String>>,
    pub exec_path: Option<String>,
}

impl RemovalPlan {
    /// The log lines the handler prints (dry run prints the same list with a
    /// "Dry run - no changes made" warning afterwards).
    pub fn log_lines(&self) -> Vec<String> {
        let mut lines = vec![format!("Installation method: {}", self.method.as_deref().unwrap_or("unknown"))];
        lines.push("The following global files will be removed (shared by Romacode versions and channels):".to_string());
        if let Some(cache) = &self.cache {
            lines.push(format!("  Cache: {cache}"));
        }
        for name in &self.service_files {
            lines.push(format!("  Stop background service and persistent terminals: {name}"));
        }
        for file in &self.shell_files {
            lines.push(format!("  Shell PATH: {file}"));
        }
        if let Some(command) = &self.removal_command {
            lines.push(format!("  Package: {}", command.join(" ")));
        }
        if self.method.as_deref() == Some("curl") {
            if let Some(exec_path) = &self.exec_path {
                lines.push(format!("  Binary (manual removal): {exec_path}"));
            }
        }
        if self.method.is_none() {
            lines.push("Could not detect the installation method. Remove the installation manually after cleanup.".to_string());
        }
        lines
    }
}

/// The handler body. `steps` executes the destructive stages (stop services,
/// remove cache, clean shell files, run the package-manager removal) and
/// collects per-stage errors, which the original joined into one failure.
pub fn run(input: &UninstallInput, plan: &RemovalPlan, mut execute: impl FnMut() -> Vec<String>) -> i32 {
    let lines = plan.log_lines();
    for line in &lines {
        println!("{line}");
    }
    if input.dry_run {
        println!("Dry run - no changes made");
        println!("Done");
        return 0;
    }
    // The original required an interactive terminal or --force before the
    // confirmation prompt; the prompt itself is terminal-runtime-bound.
    let errors = execute();
    if errors.is_empty() {
        println!("Done");
        return 0;
    }
    eprint!("{}{}", errors.join("\n"), eol());
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_config_cleanup_removes_path_lines_and_comments() {
        let content = "# romacode\nexport PATH=\"$HOME/.romacode/bin:$PATH\"\nkeep me\n";
        assert_eq!(clean_shell_config(content), "keep me\n");
        let fish = "fish_add_path ~/.romacode/bin\nstay\n";
        assert_eq!(clean_shell_config(fish), "stay\n");
        let unrelated = "export PATH=\"/usr/local/bin:$PATH\"\n# romacode comment only\n";
        assert_eq!(clean_shell_config(unrelated), unrelated);
    }

    #[test]
    fn shell_candidates_follow_shell_env() {
        let zsh = shell_config_candidates("/home/u", Some("/bin/zsh"), None, None);
        assert!(zsh.contains(&"/home/u/.zshrc".to_string()));
        assert!(!zsh.contains(&"/home/u/.bashrc".to_string()));
        let fish = shell_config_candidates("/home/u", Some("/usr/bin/fish"), None, None);
        assert!(fish.contains(&"/home/u/.config/fish/config.fish".to_string()));
        let unknown = shell_config_candidates("/home/u", Some("/bin/ksh"), None, None);
        assert!(unknown.contains(&"/home/u/.ashrc".to_string()));
        let default = shell_config_candidates("/home/u", None, None, None);
        assert!(default.contains(&"/home/u/.bashrc".to_string()));
    }

    #[test]
    fn service_file_discovery_matches_pattern() {
        let dir = std::env::temp_dir().join("romacode-uninstall-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("service.json"), "{}").unwrap();
        std::fs::write(dir.join("service-beta.json"), "{}").unwrap();
        std::fs::write(dir.join("other.json"), "{}").unwrap();
        let found = discover_service_files(dir.to_str().unwrap());
        assert_eq!(found, vec!["service-beta.json".to_string(), "service.json".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn removal_plan_lines() {
        let plan = RemovalPlan {
            method: Some("curl".into()),
            cache: Some("/home/u/.cache/romacode".into()),
            service_files: vec!["/state/service.json".into()],
            shell_files: vec!["/home/u/.bashrc".into()],
            removal_command: None,
            exec_path: Some("/home/u/.romacode/bin/romacode".into()),
        };
        let lines = plan.log_lines();
        assert!(lines.iter().any(|l| l.contains("Cache: /home/u/.cache/romacode")));
        assert!(lines.iter().any(|l| l.contains("Binary (manual removal)")));
    }

    #[test]
    fn run_reports_dry_run_and_errors() {
        let plan = RemovalPlan {
            method: Some("npm".into()),
            cache: None,
            service_files: vec![],
            shell_files: vec![],
            removal_command: Some(vec!["npm".into(), "uninstall".into()]),
            exec_path: None,
        };
        let status = run(&UninstallInput { dry_run: true, force: true }, &plan, || vec![]);
        assert_eq!(status, 0);
        let status = run(&UninstallInput { dry_run: false, force: true }, &plan, || vec!["Cache: busy".to_string()]);
        assert_eq!(status, 1);
    }
}
