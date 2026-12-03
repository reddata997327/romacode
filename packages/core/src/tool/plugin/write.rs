//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/write.ts`.
//!
//! Model-facing file-write leaf. Relative paths resolve within the active
//! location; absolute paths inside it are accepted, while explicit absolute
//! external paths retain mutation capability through a separate
//! external-directory approval before edit approval.
//!
//! Original imports:
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import { Effect, Schema } from "effect"
//!   import { FileWrite } from "../../file-write.js"
//!   import { Flag } from "../../flag.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "write";

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 2] = [
    ("path", "Path to the file to write to"),
    ("content", "Content to write to the file"),
];

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub path: String,
    pub content: String,
}

/// Tool output (TypeScript: `Output = Schema.String`).
pub type Output = String;

/// Full-tool description (TypeScript: the `description` string).
pub const DESCRIPTION: &str = "Writes a file to the local filesystem, overwriting if one exists.\n\nMissing parent directories are created automatically.\n\nUse this tool to create new files or overwrite existing files. For partial changes, use the edit tool instead.";

/// Code Mode description (TypeScript: the pinned codemode description).
pub const CODEMODE_DESCRIPTION: &str = "Create a new file or overwrite an existing file on the local filesystem, creating missing parent directories automatically. Prefer `edit` for partial changes to existing files.";

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// The tool result (TypeScript: the execute return).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolResult {
    pub output: Output,
    pub content: String,
}

/// Whether this tool is exposed through Code Mode
/// (TypeScript: the flag-driven `options.codemode`).
pub fn codeModeEnabled(fullCodemode: bool) -> bool {
    fullCodemode
}

/// The registered tool definition (TypeScript: the `editor.add` payload).
pub struct Definition {
    pub name: &'static str,
    pub description: &'static str,
    pub codemode: CodeModeRegistration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeModeRegistration {
    /// `{ codemode: false, permission: "edit" }` — direct calls only.
    Direct,
    /// `{ codemode: { pinned: true, ... } }` — pinned inside Code Mode.
    Pinned,
}

impl Definition {
    pub fn new(full_codemode: bool) -> Definition {
        Definition {
            name: NAME,
            description: DESCRIPTION,
            codemode: if full_codemode {
                CodeModeRegistration::Pinned
            } else {
                CodeModeRegistration::Direct
            },
        }
    }
}

/// Executes the write (TypeScript: the `execute` closure through
/// `fileWrite.write`). Missing parent directories are created automatically
/// by the file-write pipeline.
pub fn execute(input: &Input) -> Result<ToolResult, ToolFailure> {
    match crate::file_write::Service::new(crate::formatter::Service::new(".")).write(&crate::file_write::WriteInput {
        path: input.path.clone(),
        content: input.content.clone(),
    }) {
        Ok(written) => {
            let verb = if written.existed { "Wrote" } else { "Created" };
            let message = format!("{verb} file successfully: {}", written.resource);
            Ok(ToolResult {
                output: message.clone(),
                content: message,
            })
        }
        Err(error) => Err(ToolFailure {
            message: format!("Unable to write {}: {}", input.path, error.message()),
        }),
    }
}

/// Deferred write UX integrations remain visible at the model-facing seam.
/// TODO: Publish watcher/file-edit events after watcher integration exists.
/// TODO: Add snapshots / undo after design exists.
/// TODO: Add LSP notification and diagnostics after LSP runtime exists.
