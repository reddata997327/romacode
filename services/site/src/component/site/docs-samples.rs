//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/docs-samples.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal, For, type JSX } from "solid-js"
//   import { ogImage } from "~/lib/og"
//   import { CodeFrame, CopyButton } from "./code-frame"
//   import { ApiExample, DocsCodeGallery } from "./docs-code-gallery"
//   import { FileTree, FileTypeIcon } from "./file-type-icon"
//   import type { DocsVariantKey } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// (translation of export `DocsSamples` fell back to source preservation: ';')
pub const DOCSSAMPLES_ORIGINAL: &str = r#"export function DocsSamples(props: {
  Section: (props: { id: DocsSampleSection["id"];"#;
pub type DocsSampleSection = String /* (typeof docsSampleSections)[number] */; // original: type DocsSampleSection = (typeof docsSampleSections)[number]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsSampleSectionsItem {
    pub id: String,
    pub title: String,
    pub source: String,
    pub components: String,
}

pub fn docsSampleSections() -> Vec<DocsSampleSectionsItem> {
    vec![
        DocsSampleSectionsItem { id: "typography", title: "Typography", source: "Markdown · prose", components: "[\"typography\", \"kbd\", \"inlineCode\"]" },
        DocsSampleSectionsItem { id: "lists", title: "Lists", source: "Markdown · ul, ol, nested, task", components: "[\"lists\"]" },
        DocsSampleSectionsItem { id: "blockquote", title: "Blockquote", source: "Markdown · >", components: "[\"blockquote\"]" },
        DocsSampleSectionsItem { id: "callouts", title: "Callouts", source: "Callout.astro (note, tip, warning) · Starlight asides", components: "[\"callout\"]" },
        DocsSampleSectionsItem { id: "code-blocks", title: "Code block types", source: "Every code and terminal block type in Vercel square, no switching", components: "[\"tabs\", \"code\", \"codeTitle\", \"codeLines\", \"codeDiff\", \"terminal\", \"fileTree\", \"api\", \"config\", \"cli\", \"inlineCode\"]" },
        DocsSampleSectionsItem { id: "tabs", title: "Tabs", source: "CodeTabs.astro · PlanTabs.astro · Starlight Tabs", components: "[\"tabs\"]" },
        DocsSampleSectionsItem { id: "code", title: "Code blocks", source: "Shiki · title=… transformer · Expressive Code (v1)", components: "[\"terminal\", \"code\", \"codeTitle\", \"codeLines\", \"codeDiff\"]" },
        DocsSampleSectionsItem { id: "file-tree", title: "File tree", source: "Starlight FileTree (not used yet)", components: "[\"fileTree\"]" },
        DocsSampleSectionsItem { id: "steps", title: "Steps", source: "Numbered lists (v2) · Starlight Steps (v1)", components: "[\"steps\"]" },
        DocsSampleSectionsItem { id: "cards", title: "Cards", source: "Card.astro · CardGroup.astro", components: "[\"cards\"]" },
        DocsSampleSectionsItem { id: "tables", title: "Tables", source: "Markdown tables (36 pages)", components: "[\"tables\"]" },
        DocsSampleSectionsItem { id: "badges", title: "Badges", source: "Not used in the docs yet", components: "[\"badges\"]" },
        DocsSampleSectionsItem { id: "details", title: "Details", source: "HTML details/summary", components: "[\"details\"]" },
        DocsSampleSectionsItem { id: "media", title: "Images and video", source: "Markdown images · video embeds", components: "[\"media\"]" },
        DocsSampleSectionsItem { id: "api", title: "API reference", source: "OpenApiReference.astro · OpenApiSchema.astro", components: "[\"api\"]" },
        DocsSampleSectionsItem { id: "config", title: "Config reference", source: "config.json schema · jsonc examples", components: "[\"config\"]" },
        DocsSampleSectionsItem { id: "cli", title: "CLI reference", source: "cli/commands.mdx · public/cli.json", components: "[\"cli\"]" },
        DocsSampleSectionsItem { id: "navigation", title: "Page navigation", source: "Prev/next · breadcrumbs · edit on GitHub · last updated", components: "[\"breadcrumbs\", \"pagination\", \"editLink\", \"feedback\", \"switchers\"]" },
        DocsSampleSectionsItem { id: "chrome", title: "Docs chrome", source: "docs-lockup · search · Contents rail · V1 notice", components: "[\"search\", \"contents\"]" },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Every docs component sample, grouped as the docs use them. Shared by the review page
 * (/dev/docs-components), which wraps each sample in its option switcher and status, and the docs
 * reference page (/dev/docs), which shows each one once in its locked option under a plain heading.
 * The pages pass in how a group (Section), a sample (Sample) and a review-only note (Note) render.
 */
 children: JSX.Element }) => JSX.Element
  Sample: (props: { variant: DocsVariantKey; label?: string; children: JSX.Element }) => JSX.Element
  Note: (props: { children: JSX.Element }) => JSX.Element
  /** Extra content at the end of the Docs chrome group (the review page's version notice demo). */
  chrome?: JSX.Element
  /** Leaves the code gallery's comparisons of old options out. */
  reference?: boolean
}) {
  const [tab, setTab] = createSignal(0)
  const [plan, setPlan] = createSignal(0)
  const [file, setFile] = createSignal(0)
  return (
    <>
      <props.Section id="typography">
        <props.Sample variant="typography">
          <h1>Heading 1 · Configure Romacode</h1>
          <h2>Heading 2 · Providers</h2>
          <h3>Heading 3 · Local models</h3>
          <h4>Heading 4 · Ollama</h4>
          <h5>Heading 5 · Context limits</h5>
          <h6>Heading 6 · Notes</h6>
          <p data-slot="lead">Lead · Romacode is an open source coding agent for the terminal, desktop and web.</p>
          <p>
            Body · Run <code>romacode</code> in a project to open the terminal interface. See{" "}
            <a href="#config">Config</a> for every option, or read the{" "}
            <a href="https://github.com/reddata997327/romacode" target="_blank">
              source on GitHub
            </a>
            .
          </p>
          <p>
            <small>Small · Requires Romacode 2.0 or later.</small> The <abbr title="Agent Client Protocol">ACP</abbr>{" "}
            server speaks JSON-RPC.
          </p>
        </props.Sample>
        <props.Sample variant="kbd">
          <p>
            Press <kbd>Ctrl</kbd> + <kbd>X</kbd> then <kbd>N</kbd> to start a new session, or <kbd>Esc</kbd> to stop the
            agent.
          </p>
        </props.Sample>
        <props.Sample variant="inlineCode">
          <p>
            Set <code>model</code> in <code>romacode.jsonc</code>, then run <code>romacode run "fix the tests"</code>.
          </p>
        </props.Sample>
      </props.Section>

      <props.Section id="lists">
        <props.Sample variant="lists">
          <ul>
            <li>Agents read your project's instructions first.</li>
            <li>
              Then they can use tools
              <ul>
                <li>
                  <code>read</code>, <code>edit</code> and <code>write</code>
                </li>
                <li>
                  <code>bash</code>, with permissions
                </li>
              </ul>
            </li>
            <li>Sessions are saved, so you can come back to them.</li>
          </ul>
          <ol>
            <li>Install Romacode.</li>
            <li>
              Connect a provider with <code>/connect</code>.
            </li>
            <li>Ask for a change.</li>
          </ol>
          <ul data-slot="tasks">
            <li>
              <input type="checkbox" checked disabled /> Add <code>AGENTS.md</code>
            </li>
            <li>
              <input type="checkbox" disabled /> Configure MCP servers
            </li>
          </ul>
          <ul data-component="downloads">
            <li>
              <strong>macOS</strong> · <a href="#lists">Apple silicon</a> · <a href="#lists">Intel</a>
            </li>
            <li>
              <strong>Linux</strong> · <a href="#lists">x64</a> · <a href="#lists">ARM64</a>
            </li>
          </ul>
        </props.Sample>
      </props.Section>

      <props.Section id="blockquote">
        <props.Sample variant="blockquote">
          <blockquote>
            <p>
              Homebrew's own <code>brew install romacode</code> formula also installs Romacode 2. Each release publishes
              first to the <code>reddata997327/tap/romacode-v2</code> formula.
            </p>
          </blockquote>
        </props.Sample>
      </props.Section>

      <props.Section id="callouts">
        <props.Sample variant="callout">
          <For
            each={
              [
                ["note", "Note", "Config files are merged, so a project config overrides only the keys it sets."],
                [
                  "tip",
                  "Tip",
                  <>
                    Run <code>romacode auth login</code> to store a provider key once for every project.
                  </>,
                ],
                ["caution", "Warning", "Plugins run with your permissions. Install only plugins you trust."],
                ["danger", "Danger", "This deletes every snapshot for the project and can't be undone."],
              ] as [string, string, JSX.Element][]
            }
          >
            {([type, title, body]) => (
              <aside data-component="callout" data-type={type} aria-label={title}>
                <strong>{title}</strong>
                <div>{body}</div>
              </aside>
            )}
          </For>
          <aside data-component="callout" data-type="tip" aria-label="Tip">
            <strong>Tip</strong>
            <div>
              <p>Skip project instructions for one run.</p>
              <CodeFrame
                variant="terminal"
                kind="terminal"
                label="Terminal"
                copy="$ ROMACODE_DISABLE_PROJECT_CONFIG=1 romacode"
              >
                <pre data-component="code-block">
                  <code>
                    <span data-token="prompt">$ </span>
                    <span data-token="flag">ROMACODE_DISABLE_PROJECT_CONFIG=1</span>{" "}
                    <span data-token="command">romacode</span>
                  </code>
       "#;
