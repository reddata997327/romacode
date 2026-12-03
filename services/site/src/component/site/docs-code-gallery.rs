//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/docs-code-gallery.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal, For, Show, type JSX } from "solid-js"
//   import { CodeCollapse, CodeFrame, CodeLines, CopyButton } from "./code-frame"
//   import { FileTree, FileTypeIcon } from "./file-type-icon"
//   import { docsInstalls } from "~/lib/docs-content"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DocsCodeGallery(_props: String /* { reference?: boolean } */) {
    // return (
    //     <div data-slot="code-gallery">
    //       <Item name="Plain code" when="A snippet that isn't a file and isn't run, like a type or a short example.">
    //         <CodeFrame variant="code" kind="code" label="TypeScript" copy={permissionType}>
    //           <pre>
    //             <code>{permissionType}</code>
    //           </pre>
    //         </CodeFrame>
    //       </Item>
    //
    //       <Item name="File name header" when="Tells the reader which file the code goes in.">
    //         <CodeFrame variant="codeTitle" kind="file" label="romacode.jsonc" copy={configFile}>
    //           <pre>
    //             <code>{configFile}</code>
    //           </pre>
    //         </CodeFrame>
    //       </Item>
    //
    //       <Show when={!props.reference}>
    //         <Item
    //           name="File icon options"
    //           when="The desktop app's file-type icons, in colour or in the label grey. ★ Colour is recommended."
    //         >
    //           <div data-slot="gallery-options">
    //             <For
    //               each={
    //                 [
    //                   ["color", "★ Colour (the desktop app's icons)"],
    //                   ["mono", "Monochrome (currentColor)"],
    //                 ] as const
    //               }
    //             >
    //               {([mode, name]) => (
    //                 <div data-file-icons={mode}>
    //                   <p data-slot="option-name">{name}</p>
    //                   <Tabs files label="Files" items={files} />
    //                   <CodeFrame variant="fileTree" kind="tree" label="Files">
    //                     <FileTree tree={tree} />
    //                   </CodeFrame>
    //                 </div>
    //               )}
    //             </For>
    //           </div>
    //         </Item>
    //       </Show>
    //
    //       <Item name="Multi-file tabs" when="One change across several files, one tab per file.">
    //         <Tabs files label="Files" items={files} />
    //       </Item>
    //
    //       <Item name="Package-manager tabs" when="The same install command in npm, bun, pnpm and yarn.">
    //         <Tabs
    //           label="Package manager"
    //           items={docsInstalls
    //             .filter((item) => ["npm", "bun", "pnpm", "yarn"].includes(item.label))
    //             .map((item) => ({ label: item.label, code: item.code, shell: true }))}
    //         />
    //       </Item>
    //
    //       <Item name="Terminal command" when="Something to paste into a shell; Copy drops the $ prompt.">
    // // ... (truncated 256 lines)
}
pub fn ApiExample() {
    // const [status, setStatus] = createSignal(0)
    //   const responses = [
    //     { label: "200 OK", body: response },
    //     { label: "404 Not found", body: notFound },
    //   ]
    //   return (
    //     <div data-component="api-operation">
    //       <p data-slot="api-head">
    //         <span data-component="badge" data-method="get">
    //           GET
    //         </span>{" "}
    //         <code>/session/{"{sessionID}"}/message</code>
    //       </p>
    //       <div data-slot="api-body">
    //         <p>List the messages in a session, oldest first.</p>
    //         <div data-slot="api-table">
    //           <table>
    //             <thead>
    //               <tr>
    //                 <th>Name</th>
    //                 <th>In</th>
    //                 <th>Type</th>
    //                 <th>Required</th>
    //                 <th>Description</th>
    //               </tr>
    //             </thead>
    //             <tbody>
    //               <For each={apiParameters}>
    //                 {(row) => (
    //                   <tr>
    //                     <td>
    //                       <code>{row.name}</code>
    //                     </td>
    //                     <td>{row.in}</td>
    //                     <td>
    //                       <span data-slot="ref-type">{row.type}</span>
    //                     </td>
    //                     <td>
    //                       <span data-slot="ref-required" data-required={row.required ? "" : undefined}>
    //                         {row.required ? "Required" : "Optional"}
    //                       </span>
    //                     </td>
    //                     <td>{row.description}</td>
    //                   </tr>
    //                 )}
    //               </For>
    //             </tbody>
    //           </table>
    //         </div>
    //         <Terminal lines={["$ curl http://127.0.0.1:4096/session/ses_01JC4X/message?limit=1"]} label="Request" />
    //         <div data-component="code-tabs" data-status="">
    //           <div data-slot="tabs" role="tablist" aria-label="Response status">
    //             <For each={responses}>
    //               {(item, index) => (
    //                 <button
    //                   type="button"
    //                   role="tab"
    //                   aria-selected={status() === index() ? "true" : "false"}
    //                   tabIndex={status() === index() ? 0 : -1}
    //                   onClick={() => setStatus(index())}
    // // ... (truncated 14 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Every docs code block type at once, in Vercel square (the chosen code style), whatever the
 * kitchen sink's switchers say: docs-variants.css styles [data-slot="code-gallery"] as option 6.
 * Content is from the docs (src/docs/content), with models reading Claude Opus 5.5.
 */


function Item(props: { name: string; when: string; children: JSX.Element }) {
  return (
    <figure data-slot="gallery-item">
      <figcaption>
        <b>{props.name}</b> · {props.when}
      </figcaption>
      {props.children}
    </figure>
  )
}

// A shell block: "$ " lines are commands (coloured, copied without the prompt), the rest output.
function Terminal(props: { lines: string[]; copy?: string; label?: string }) {
  const commands = () => props.lines.filter((line) => line.startsWith("$ ")).join("\n")
  return (
    <CodeFrame variant="terminal" kind="terminal" label={props.label ?? "Terminal"} copy={props.copy ?? commands()}>
      <pre data-component="code-block">
        <code>
          <For each={props.lines}>
            {(line, index) => (
              <>
                <Show when={line.startsWith("$ ")} fallback={<span data-token="output">{line}</span>}>
                  <span data-token="prompt">$ </span>
                  <Shell command={line.slice(2)} />
                </Show>
                {index() < props.lines.length - 1 ? "\n" : ""}
              </>
            )}
          </For>
        </code>
      </pre>
    </CodeFrame>
  )
}

// A rough shell highlighter: the first word, flags, quoted strings, URLs, pipes and assignments.
function Shell(props: { command: string }) {
  const parts = () => props.command.match(/"[^"]*"|'[^']*'|\s+|[^\s]+/g) ?? []
  const first = () => parts().findIndex((part) => part.trim() && !/^[A-Z_]+=/.test(part))
  const token = (part: string, index: number) => {
    if (!part.trim()) return undefined
    if (index === first()) return "command"
    if (/^[A-Z_]+=/.test(part) || part.startsWith("-")) return "flag"
    if (/^["']/.test(part) || /^https?:/.test(part)) return "string"
    if (part === "|" || part === "&&") return "operator"
    return undefined
  }
  return (
    <For each={parts()}>
      {(part, index) => (
        <Show when={token(part, index())} fallback={part}>
          {(kind) => <span data-token={kind()}>{part}</span>}
        </Show>
      )}
    </For>
  )
}

// A reference table: "code" cells are mono names in ink, "type" cells muted mono, the rest text.
function Table(props: { head: string[]; kinds: ("code" | "type" | "text")[]; rows: string[][] }) {
  return (
    <div data-slot="gallery-table">
      <table>
        <thead>
          <tr>
            <For each={props.head}>{(cell) => <th>{cell}</th>}</For>
          </tr>
        </thead>
        <tbody>
          <For each={props.rows}>
            {(row) => (
              <tr>
                <For each={row}>
                  {(cell, index) => (
                    <td>
                      <Show when={cell && props.kinds[index()] !== "text" && props.kinds[index()]} fallback={cell}>
                        {(kind) => (kind() === "code" ? <code>{cell}</code> : <span data-slot="ref-type">{cell}</span>)}
                      </Show>
                    </td>
                  )}
                </For>
              </tr>
            )}
          </For>
        </tbody>
      </table>
    </div>
  )
}

/**
 * The API reference's endpoint card (option 7, the default): the method and path in the header, the
 * description, the parameters as a definition table, then a request and the responses by status,
 * all on the code surface. Shared by the gallery and the kitchen sink's API sample.
 */


const apiParameters = [
  { name: "sessionID", in: "path", type: "string", required: true, description: "The session to read." },
  { name: "limit", in: "query", type: "number", required: false, description: "How many messages to return." },
]

const notFound = `{
  "error": "session_not_found",
  "message": "No session with ID ses_01JC4X."
}`

// Tabs in the block's header (package managers or files), with a working Copy for the open tab.
function Tabs(props: { label: string; files?: boolean; items: { label: string; code: string; shell?: boolean }[] }) {
  const [open, setOpen] = createSignal(0)
  const keyDown = (event: KeyboardEvent, index: number) => {
    if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return
    event.preventDefault()
    const next = (index + (event.key === "ArrowRight" ? 1 : -1) + props.items.length) % props.items.length
    setOpen(next)
    const tab = (event.currentTarget as HTMLElement).parentElement?.children[next]
    if (tab instanceof HTMLElement) tab.focus()
  }
  return (
    <div data-component="code-tabs" data-files={props.files ? "" : undefined}>
      <div data-slot="tabs" role="tablist" aria-label={props.label}>
        <For each={props.items}>
          {(item, index) => (
            <button
              type="button"
              role="tab"
              aria-selected={open() === index() ? "true" : "false"}
              tabIndex={open() === index() ? 0 : -1}
              onClick={() => setOpen(index())}
              onKeyDown={(event) => keyDown(event, index())}
            >
              <Show when={props.files}>
                <FileTypeIcon path={item.label} />
              </Show>
              {item.label}
            </button>
          )}
        </For>
      </div>
      <div data-slot="code" role="tabpanel">
        <code>
          <Show when={props.items[open()].shell} fallback={props.items[open()].code}>
            <Shell command={props.items[open()].code} />
          </Show>
        </code>
        <CopyButton slot="copy" text={props.items[open()].code} />
      </div>
    </div>
  )
}

const permissionType = `type Permission = {
  action: string
  resource: string
  effect: "allow" | "deny" | "ask"
}`

const configFile = `{
  "$schema": "https://github.com/reddata997327/romacode/config.json",
  "model": "romacode/claude-opus-5"#;
