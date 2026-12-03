//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/gui-plugins/workspace.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Romacode } from "@romacode/client/promise"
//   import { createData } from "@romacode/client/solid"
//   import { reviewDiffs } from "@romacode/session-ui/lab"
//   import { createSignal } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { createFileTreeStore } from "@/workspaces/files/tree-store"
//   import { createPathHelpers } from "@/workspaces/files/path"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum ChangesScenario {
    Changes,
    Clean,
    ReadError,
    Offline,
}
impl ChangesScenario {
    pub fn as_str(&self) -> &'static str {
        match self {
            ChangesScenario::Changes => "Changes",
            ChangesScenario::Clean => "Clean",
            ChangesScenario::ReadError => "Read error",
            ChangesScenario::Offline => "Offline",
        }
    }
}
pub fn createWorkspace(_scenario: ChangesScenario, _delivery: String /* () => ComposerDelivery | undefined = () => undefined */) {
    // const location = { directory: root }
    //
    //   const paths = [...contents.keys()]
    //
    //   const search = (query: string) => paths.filter((path) => path.toLowerCase().includes(query.toLowerCase()))
    //
    //   let failRead = scenario === "Read error"
    //
    //   const request = async (input: RequestInfo | URL) => {
    //     const url = new URL(input instanceof Request ? input.url : input)
    //
    //     if (url.pathname === "/api/fs/find") {
    //       const data = search(url.searchParams.get("query") ?? "").map((path) => ({ path, type: "file" }))
    //
    //       return Response.json({ location, data })
    //     }
    //
    //     if (url.pathname === "/api/vcs/diff") {
    //       if (failRead) {
    //         failRead = false
    //         return Response.json({ message: "Could not read the working tree" }, { status: 503 })
    //       }
    //
    //       return Response.json({ location, data: scenario === "Clean" ? [] : reviewDiffs })
    //     }
    //
    //     if (url.pathname === "/api/session/session-lab/diff") return Response.json({ data: [] })
    //
    //     throw new Error(`Unconfigured workspace fixture: ${url.pathname}`)
    //   }
    //
    //   const client = Romacode.make({
    //     baseUrl: "https://workspace.invalid",
    //     fetch: Object.assign(request, { preconnect() {} }),
    //   })
    //
    //   const data = createData({ api: () => client, directory: root, event: { on: () => () => {}, listen: () => () => {} } })
    //
    //   const project = {
    //     id: "status-checks",
    //     name: "Status checks",
    //     worktree: root,
    //     worktrees: [],
    //     sandboxes: [],
    //     vcs: "git" as const,
    //     time: { created: 1, updated: 1, active: 1 },
    //   }
    //
    //   const session: MountedSession = {
    //     key: "lab\nsession-lab",
    //     id: "session-lab",
    //     tab: "lab",
    //     directory: root,
    //     location,
    //     pending: false,
    //     project,
    //     listedProject: project,
    //     local: true,
    //     visit: {},
    //     background: [],
    // // ... (truncated 124 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const root = "/workspace/status-checks"

const markdown = `---
owner: Release engineering
status: In review
---
# Status checks

Use this workspace to review the active status label before the next release.

## Verification

1. Confirm the status changes to **Running checks**.
2. Review the [check results](docs/checks.csv).
3. Check the [implementation](src/status.ts) before signing off.
`

const contents = new Map<string, FileContent>([
  ["README.md", { type: "text", content: markdown }],
  [
    "src/status.ts",
    { type: "text", content: 'export const activeLabel = "Running checks"\nexport const idleLabel = "Ready"\n' },
  ],
  [
    "docs/checks.csv",
    {
      type: "text",
      content:
        "Check,Owner,Result\nStatus label,Interface,Passed\nLine comments,Review,Passed\nPage layout,Documents,Pending\n",
    },
  ],
  [
    "docs/protected.docx",
    {
      type: "binary",
      encoding: "base64",
      // Compound File signature of password-protected Office files. The viewer diagnoses it before loading an engine.
      content: "0M8R4KGxGuE=",
      mimeType: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    },
  ],
])

/** `delivery` reads how the composer would send a comment now; undefined while nothing can be sent. */"#;
