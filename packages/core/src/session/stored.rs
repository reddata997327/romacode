//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/stored.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { FileAttachment, MediaRef } from "@romacode/schema/prompt"
//   import { optional } from "@romacode/schema/schema"
//   import { SessionInbox } from "@romacode/schema/session-inbox"
//   import { Tool } from "@romacode/schema/tool"
//   import { SessionMessage } from "./message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Ref_SOURCE: &str = r#"MediaRef"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Ref = MediaRef; // original: type Ref = MediaRef
pub const refHash_SOURCE: &str = r#"(ref: Ref) => ref.slice("media:".length)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ref_SOURCE: &str = r#"(hash: string): Ref => `media:${hash}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FileRef = String; // original interface had only unsupported members
pub const FileRef_SOURCE: &str = r#"Schema.Struct({ ...attachment, uri: Ref })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const File_SOURCE: &str = r#"Schema.Union([FileAttachment, FileRef])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type File = String /* typeof File.Type */; // original: type File = typeof File.Type
pub type ToolFileRef = String; // original interface had only unsupported members
pub const ToolFileRef_SOURCE: &str = r#"Schema.Struct({ ...Tool.FileContent.fields, uri: Ref })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UserPayload = String; // original interface had only unsupported members
pub const UserPayload_SOURCE: &str = r#"Schema.Struct({ ...SessionInbox.UserPayload.fields, files })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type User = String; // original interface had only unsupported members
pub const User_SOURCE: &str = r#"Schema.Struct({ ...SessionMessage.User.fields, files })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Stored rows may reference a `blob` row as `media:` and the lowercase hex SHA-256 of its raw bytes. The blob
 * row holds the bytes and size; the ref names no server route.
 */
/** The `blob` hash a {@link Ref} names. */
/** The {@link Ref} naming a `blob` hash. */
const { data: _, ...attachment } = FileAttachment.fields

/** A user file whose bytes live in `blob`. */

/** A tool result file whose bytes live in `blob`. */

const files = Schema.Array(File).pipe(optional)

/** A `session_inbox` user payload as stored, whose files may be refs. */

/** A `session_message` user message as stored, whose files may be refs. */"#;
