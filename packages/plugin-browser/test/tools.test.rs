//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/test/tools.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { mkdir, mkdtemp, rm, symlink } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import { basename, dirname, join } from "node:path"
//   import { pathToFileURL } from "node:url"
//   import { runInNewContext } from "node:vm"
//   import { Effect, Schema } from "effect"
//   import { Browser } from "../src/rpc.js"
//   import { BrowserFiles } from "../src/files.js"
//   import { BrowserSkill } from "../src/skill.js"
//   import { BrowserTools } from "../src/tools.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const tabID = Browser.TabID.make(`tab_${crypto.randomUUID()}`)
const navigate = (url: string) => BrowserTools.normalizeAction({ type: "navigate", tabID, url })

test("model-written aliases decode to canonical desktop actions; conflicting choices fail before dispatch", () => {
  const ref = Browser.Ref.make("e4")
  const fileID = Browser.FileID.make(`file_${crypto.randomUUID()}`)
  const parse = (input: Exclude<Browser.Input, { type: "wait" }>) => {
    const { type, ...fields } = input
    const operation = Browser.Operations.find(op => op.name === type)!
    Schema.decodeUnknownSync(operation.input)(fields)
    return BrowserTools.normalizeAction(input)
  }
  expect(parse({ type: "find", tabID, query: "Save" })).toEqual({ type: "find", tabID, text: "Save" })
  expect(parse({ type: "fill", tabID, ref, value: "" })).toEqual({ type: "fill", tabID, ref, text: "" })
  expect(parse({ type: "files.get", tabID, id: fileID })).toEqual({ type: "files.get", tabID, fileID })
  expect(parse({ type: "network.get", tabID, requestID: "r1", includeResponseBody: true })).toEqual({ type: "network.get", tabID, id: "r1", includeResponseBody: true })
  expect(() => parse({ type: "fill", tabID, ref, text: "keep", value: "replace" })).toThrow("Conflicting")
  expect(() => parse({ type: "find", tabID })).toThrow("Missing text")
  expect(() => parse({ type: "evaluate", tabID, expression: "1", code: "2" })).toThrow("Conflicting")
  expect(parse({ type: "evaluate", tabID, expression: "1", script: "1" })).toEqual({ type: "evaluate", tabID, script: "1" })
})

test("built-in browser skill uses a virtual skill:// URI", () => {
  expect(String(BrowserSkill.info.path)).toBe("skill://browser/SKILL.md")
})

test("URL normalization refuses extension pages, which would run with the extension's privileges", () => {
  for (const url of [
    "chrome-extension://abcdefghijklmnopabcdefghijklmnop/options.html",
    "moz-extension://x/popup.html",
    "blob:chrome-extension://abcdefghijklmnopabcdefghijklmnop/0b6f7c2e",
  ]) {
    expect(() => navigate(url)).toThrow(Browser.extensionPageRefusal(url))
    expect(() => BrowserTools.normalizeAction({ type: "tabs.open", url })).toThrow(
      "Agent browser tools cannot open extension pages",
    )
  }
})

test("URL normalization rejects filesystem paths instead of treating them as hostnames", () => {
  // 58 calls passed a local file as the url of tabs.open or navigate; the error names it and says to pass it as path.
  for (const path of ["/tmp/page.html", "./page.html", "../page.html", "C:\\Users\\me\\page.html", "D:/page.html", "~/report.html"]) {
    expect(() => navigate(path)).toThrow(
      `${JSON.stringify(path)} is a local file, not a web address. Pass it as path: browser.navigate({ tabID, path }).`,
    )
    expect(() => BrowserTools.normalizeAction({ type: "tabs.open", url: path })).toThrow(
      `${JSON.stringify(path)} is a local file, not a web address. Pass it as path: browser.tabs.open({ path }).`,
    )
  }
  expect(() => navigate("ftp://example.com/file")).toThrow(
    '"ftp://example.com/file" is not a browser URL. Use an http:// or https:// address',
  )
  expect(() => navigate("https://user:secret@example.com")).toThrow("is not a browser URL")
  expect(navigate("example.com/docs")).toEqual({ type: "navigate", tabID, url: "https://example.com/docs" })
  expect(navigate("localhost:8000")).toEqual({ type: "navigate", tabID, url: "http://localhost:8000/" })
  // A subdomain of localhost is this machine too, as the pane's address bar reads it.
  expect(navigate("app.localhost:3000")).toEqual({ type: "navigate", tabID, url: "http://app.localhost:3000/" })
  expect(BrowserTools.normalizeAction({ type: "tabs.open" })).toEqual({ type: "tabs.open" })
  expect(BrowserTools.normalizeAction({ type: "tabs.open", url: " " })).toEqual({
    type: "tabs.open",
    url: "about:blank",
  })
})

test("a workspace file takes one route, whichever parameter names it", () => {
  const open = (input: { url?: string; path?: string; focus?: boolean }) => BrowserTools.normalizeAction({ type: "tabs.open", ...input })
  const move = (input: { url?: string; path?: string }) => BrowserTools.normalizeAction({ type: "navigate", tabID, ...input })
  // A path, or the address tabs.list shows for a file's tab: file: for this machine's workspace, workspace: for a remote server's.
  const addresses = ["file:///D:/site/index.html", "workspace://ses_1/site/index.html"]
  for (const file of ["site/index.html", " site/index.html#L2 ", "C:\\repo\\site\\index.html", "../outside.html", ...addresses]) {
    expect(open({ path: file })).toEqual({ type: "preview", path: file.trim() })
    expect(move({ path: file })).toEqual({ type: "navigate.path", tabID, path: file.trim() })
  }
  for (const url of addresses) {
    expect(open({ url })).toEqual({ type: "preview", path: url })
    expect(move({ url })).toEqual({ type: "navigate.path", tabID, path: url })
  }
  // A workspace file is always shown to the person, so focus does not travel with it.
  expect(open({ path: "site/index.html", focus: false })).toEqual({ type: "preview", path: "site/index.html" })
  expect(() => open({ url: "https://example.com", path: "site/index.html" })).toThrow("browser.tabs.open takes url or path, not both.")
  expect(() => move({ url: "https://example.com", path: "site/index.html" })).toThrow("browser.navigate takes url or path, not both.")
  expect(() => move({})).toThrow("browser.navigate needs url or path")
  // The address a file's tab loads from names a grant, not a file. The refusal says what to pass instead.
  for (const input of [{ url: "oc-preview://abc/site/index.html" }, { path: "oc-preview://abc/site/index.html" }]) {
    expect(() => open(input)).toThrow("Pass the file's own path to browser.tabs.open({ path })")
    expect(() => move(input)).toThrow("Pass the file's own path to browser.navigate({ tabID, path })")
  }
  for (const path of ["https://example.com/report.html", "skill://browser/SKILL.md", " "]) {
    expe"#;
