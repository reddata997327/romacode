//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/file.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Component, JSX } from "solid-js"
//   import type { ArtifactKind } from "@romacode/util/artifact"
//   import type { ChangeKind } from "./review.js"
//   import { Contract, Registry } from "./core.js"
//   import type { MountedSession, SessionScreen } from "./host-apis.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileTreeProps {
    pub screen: SessionScreen,
    pub session: MountedSession,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileListProps {
    pub screen: SessionScreen,
    pub session: MountedSession,
    pub files: Vec<String /* readonly string */>,
    pub kinds: Option<String /* ReadonlyMap<string, ChangeKind> */>,
    pub active: Option<String>,
    pub highlighted: Option<String>,
}
pub type FileTree = String; // original interface had only unsupported members
pub const FileTree_SOURCE: &str = r#"Contract.define<FileTree, "file.tree">("file.tree")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenInAppProps {
    pub screen: SessionScreen,
    pub session: MountedSession,
}
pub type OpenInApp = String; // original interface had only unsupported members
pub const OpenInApp_SOURCE: &str = r#"Contract.define<OpenInApp, "file.openInApp">("file.openInApp")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileViewerProps {
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileViewer {
    pub kinds: Vec<String /* readonly ArtifactKind */>,
    pub View: String /* Component<FileViewerProps> */,
}
pub const FileViewer_SOURCE: &str = r#"Registry.define<FileViewer>("file.viewer")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** What `FileTree.Tree` renders: a tree of only the allowed workspace files. */
: ReadonlyMap<string, ChangeKind>
  /** Text after a folder row's name, such as how many entries it has. */
  readonly labels?: ReadonlyMap<string, string>
  /** The selected file's path, if any. */
  readonly active?: string
  /**
   * Runs when the user picks a file.
   *
   * @param path - The picked file's path.
   */
  onFileClick(path: string): void
}

/** What `FileTree.List` renders: a flat list of workspace files. */


/** The file browser's virtualized tree and flat list, for other panels that list workspace files. */


/** The file plugin provides this. */
/** What `OpenInApp.Button` opens. */


/** The desktop "Open in" button, for a panel header such as the review's. */


/** The file plugin provides this. */
/** What a `FileViewer`'s `View` receives. */
*
   * The file could not be opened; the file view shows its binary placeholder instead, with `reason` when given.
   *
   * @param reason - Why, for the placeholder.
   */
  onError(reason?: string): void
}

/** A viewer for a kind of file the file view does not render itself, such as an Office document. */


/** Viewers for file kinds the file view does not render itself. Contribute one with `ctx.add(FileViewer, viewer)`. */"#;
