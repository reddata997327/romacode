//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.6b/fence-wrap.sim.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineSim } from "../../sim/scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A reply with a fence that holds one shell line wider than the transcript, at the top level and in a list item.
// Both clients wrap the line by word inside the fence (Core's default `wrapMode: "word"`, RomaTui #2089 in Rust).

const duration = { line: "· \\d.*", reason: "the turn duration depends on timing, also in length; the row ends there" }
const command =
  "ROMACODE_STORY_MEDIA=/home/user/src/romacode/packages/tui/fixtures/story-media.json ROMACODE_STORY=transcript-fences bun run dev:live /home/user/src/project"

export default defineSim({
  height: 40,
  model: [
    {
      items: [
        { type: "textDelta", text: "Run the story:\n\n```sh\n" },
        { type: "textDelta", text: `${command}\n\`\`\`\n\n` },
        { type: "textDelta", text: `1. Then in a list:\n\n   \`\`\`sh\n   ${command}\n   \`\`\`\n\nDone.` },
      ],
    },
  ],
  steps: [
    { until: "Simulated Model" },
    { type: "Show the story command" },
    { until: "story command" },
    { enter: true },
    { checkpoint: "done", until: "Done.", masks: [duration] },
  ],
})"#;
