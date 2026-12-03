//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/stream-v2.image.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageAssistantTool, SessionMessageUser } from "@romacode/client/promise"
//   import { deduplicateVisibleImages } from "../prompt/attachment"
//   import { toolDisplayContent } from "../util/tool-display"
//   import type { StreamCommit } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ImageCommit = String /* StreamCommit & { image: string */; // original: type ImageCommit = StreamCommit & { image: string
// Original TypeScript signature (returns ImageCommit[]).
pub fn userImageCommits(_messageID: String, _files: String /* SessionMessageUser["files"] */) {
    // return deduplicateVisibleImages(files ?? [])
    //     .filter((file) => file.mime.startsWith("image/"))
    //     .map((file, index) => ({
    //       kind: "user",
    //       source: "system",
    //       text: file.name ?? file.mention?.text ?? `[Image ${index + 1}]`,
    //       image: `data:${file.mime};base64,${file.data}`,
    //       phase: "final",
    //       messageID,
    //       partID: `image:${index}`,
    //     }))
}
// Original TypeScript signature (returns ImageCommit[]).
pub fn toolImageCommits(_part: SessionMessageAssistantTool, _messageID: String) {
    // return toolDisplayContent(part.state)
    //     .flatMap((content) =>
    //       content.type === "file" && content.mime.startsWith("image/") && content.uri.startsWith("data:image/")
    //         ? [content]
    //         : [],
    //     )
    //     .map((content, index) => ({
    //       kind: "tool",
    //       source: "tool",
    //       text: content.name ?? `[Image ${index + 1}]`,
    //       image: content.uri,
    //       phase: "final",
    //       messageID,
    //       partID: `prt_${part.id}:image:${index}`,
    //     }))
}
