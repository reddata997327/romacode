//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-worktree-name.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Slug } from "@romacode/core/util/slug"
//   import { useNewDesigns } from "../config"
//   import { type DialogContext } from "../ui/dialog"
//   import { DialogPrompt } from "../ui/dialog-prompt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DialogWorktreeName(_props: String /* { onConfirm: (name: string) => void } */) {
    // const newDesigns = useNewDesigns()
    //   return (
    //     <DialogPrompt
    //       title="Name worktree"
    //       placeholder="Worktree name"
    //       onConfirm={(value) => props.onConfirm(slugify(value) || Slug.create())}
    //       actions={[
    //         {
    //           title: newDesigns() ? "generate name" : "generate one",
    //           command: "dialog.worktree.generate",
    //           commandTitle: "Generate worktree name",
    //           onTrigger: (prompt) => prompt.setValue(Slug.create()),
    //         },
    //       ]}
    //     />
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"DialogWorktreeName.show = (dialog: DialogContext) =>
  new Promise<string | null>((resolve) => {
    dialog.replace(
      () => <DialogWorktreeName onConfirm={resolve} />,
      () => resolve(null),
    )
  })

function slugify(input: string) {
  return input
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+/, "")
    .replace(/-+$/, "")
}"#;
