//! Rust counterpart of the TypeScript module `romacode/script/release.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { Romacode } from "@romacode/client"
//   import { Service } from "@romacode/client/service"
//   import { parse } from "@romacode/script/highlights"
//   import { rm } from "fs/promises"
//   import path from "path"
//   import { parseArgs } from "util"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const root = path.resolve(import.meta.dir, "..")
// Commits that only touch these folders, such as the console, the data site, services, docs, websites, and infra, are
// left out of the changelog.
const changelogExclusions = [
  ":(exclude)packages/console",
  ":(exclude)packages/data",
  ":(exclude)services",
  ":(exclude)infra",
]
const review = path.join(root, "RELEASE_REVIEW.md")
const { values, positionals } = parseArgs({
  args: Bun.argv.slice(2),
  options: {
    from: { type: "string", short: "f" },
    to: { type: "string", short: "t", default: "HEAD" },
    print: { type: "boolean", default: false },
    help: { type: "boolean", short: "h", default: false },
  },
  allowPositionals: true,
})
const version = positionals[0] ?? "patch"

if (values.help) {
  console.log(`Usage: ./script/release.ts [major|minor|patch|version]
       ./script/release.ts --print [--from <tag>] [--to <ref>]

Generates release notes and a public API review, opens the result in your
editor, and asks for confirmation before triggering the release workflow.

The editor is selected from $VISUAL, then $EDITOR, and defaults to vim.

Options:
  -f, --from <tag>   Previous release tag (default: latest stable V2 tag)
  -t, --to <ref>     Ending ref (default: HEAD)
      --print        Print the generated review and exit without releasing`)
  process.exit(0)
}

const input = ["major", "minor", "patch"].includes(version)
  ? ["-f", `bump=${version}`]
  : /^\d+\.\d+\.\d+(?:[-.][0-9A-Za-z.-]+)?$/.test(version)
    ? ["-f", `version=${version}`]
    : undefined

if (!input || positionals.length > 1 || (!values.print && (values.from || values.to !== "HEAD"))) {
  console.error("Usage: ./script/release.ts [major|minor|patch|version]")
  console.error("       ./script/release.ts --print [--from <tag>] [--to <ref>]")
  process.exit(1)
}

process.chdir(root)

console.log("\n=== Generating changelog ===\n")
await rm(review, { force: true })
await $`git fetch origin "+refs/tags/v2.*:refs/tags/v2.*" "+refs/heads/v1:refs/remotes/origin/v1"`
const base =
  values.from ??
  (await $`git tag --list "v2.*" --sort=-version:refname`.text()).split("\n").find((tag) => /^v2\.\d+\.\d+$/.test(tag))
if (!base) throw new Error("No stable V2 release tag was found")
console.log(`Comparing ${base}..${values.to}`)
const commits = (await $`git log --format=${"%h %s"} ${commitRange(base, values.to)}`.text()).trim()
if (!commits) throw new Error(`No Romacode or client changes were found since ${base}`)
console.log(`Found ${commits.split("\n").length} commits for the changelog`)
await generateReview(base, values.to, commits)

if (!(await Bun.file(review).exists())) throw new Error("Romacode did not create RELEASE_REVIEW.md")
if (values.print) {
  process.stdout.write(await Bun.file(review).text())
  process.exit(0)
}

const editor = Bun.spawn(["sh", "-c", 'exec ${VISUAL:-${EDITOR:-vim}} "$1"', "release", review], {
  cwd: root,
  env: process.env,
  stdin: "inherit",
  stdout: "inherit",
  stderr: "inherit",
})
if ((await editor.exited) !== 0) {
  console.error("Release cancelled because the editor exited with an error")
  process.exit(1)
}

const document = await Bun.file(review).text()
const notes = document.match(/<!-- changelog:start -->\s*([\s\S]*?)\s*<!-- changelog:end -->/)
if (!notes) throw new Error("Release review is missing its changelog markers")
const releaseNotes = notes[1].trim()
if (!releaseNotes) throw new Error("Release review has no changelog")

const highlights = parse(releaseNotes)
highlights.problems.forEach((problem) => console.warn(`Warning: ${problem}`))
console.log(
  highlights.items.length
    ? `TUI highlights will show:\n${highlights.items.map((item) => `  - ${item.title}`).join("\n")}`
    : "TUI highlights will not show for this release",
)

const answer = prompt(`Trigger the ${version} release? [y/N]`)
if (answer?.trim().toLowerCase() !== "y" && answer?.trim().toLowerCase() !== "yes") {
  console.log("Release cancelled")
  process.exit(0)
}

await $`gh workflow run release.yml --ref dev ${input} -f release_notes=${releaseNotes}`
console.log(`Triggered the ${version} release`)

async function generateReview(base: string, head: string, commits: string) {
  const endpoint = await Service.ensure()
  const client = Romacode.make({
    baseUrl: endpoint.url,
    headers: Service.headers(endpoint),
    fetch: ((request: RequestInfo | URL, init?: RequestInit) =>
      fetch(request, { ...init, timeout: false } as BunFetchRequestInit)) as typeof fetch,
  })
  const controller = new AbortController()
  const events = client.event.subscribe({ signal: controller.signal })[Symbol.asyncIterator]()
  const connected = await events.next()
  if (connected.done) throw new Error("Romacode event stream disconnected")

  const session = await client.session.create({
    title: `Review ${version} release`,
    location: { directory: root },
    model: { providerID: "romacode", id: "gpt-5.6-sol", variant: "low" },
    permissions: [
      { action: "*", resource: "*", effect: "deny" },
      { action: "read", resource: "*", effect: "allow" },
      { action: "glob", resource: "*", effect: "allow" },
      { action: "grep", resource: "*", effect: "allow" },
      { action: "shell", resource: "git *", effect: "allow" },
      { action: "shell", resource: "gh *", effect: "allow" },
    ],
  })

  const completed = (async () => {
    while (true) {
      const next = await events.next()
      if (next.done) throw new Error("Romacode event stream disconnected during release review")
      if (!("sessionID" in next.value.data) || next.value.data.sessionID !== session.id) continue
      if (next.value.type === "session.execution.succeeded") return
      if (next.value.type === "session.execution.failed") throw new Error(next.value.data.error.message)
      if (next.value.type === "session.execution.interrupted")
        throw new Error(`Romacode release review was interrupted: ${next.value.data.reason}`)
    }
  })()

  try {
    await client"#;
