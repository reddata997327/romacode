//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/tools.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { Tool } from "@romacode/schema/tool"
//   import { Clock, Duration, Effect, Option, Result, Schema } from "effect"
//   import { Base64 } from "effect/encoding"
//   import { relative, sep } from "node:path"
//   import { Script } from "node:vm"
//   import type { BrowserConnection } from "./connection.js"
//   import { BrowserFiles } from "./files.js"
//   import { artifactKind } from "@romacode/util/artifact"
//   import { remotePath, workspacePrefix } from "./preview-path.js"
//   import { Browser } from "./rpc.js"
//   import { BrowserSkill } from "./skill.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const register_SOURCE: &str = r#"Effect.fn("BrowserTools.register")(function* (
  ctx: Pick<Context, "tool" | "skill" | "location" | "permission">,
  connection: BrowserConnection.Connection,
) {
  // Element waits probe the page on every poll"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Exclude<Browser.Action,).
pub fn normalizeAction(_action: String /* Exclude<Browser.Input */, ___readonly_type___wait____: String) {
    // type: "wait"
}
pub type WaitPlan = String /* { readonly timeoutMs: number */; // original: type WaitPlan = { readonly timeoutMs: number
// Original TypeScript signature (returns WaitPlan).
pub fn waitPlan(_input: WaitInput) {
    // const timeoutMs = Math.min(Browser.MAX_WAIT_MS, Math.round(input.timeoutMs ?? input.timeout ?? 10_000))
    //   // Playwright MCP's `time` is in seconds
}
// Original TypeScript signature (async in the original).
pub fn asyncBody(_script: String) {
    // if (!/\b(?:return|await)\b/.test(script) || compiles(script)) return script
    //   const expression = `(async () => (\n${script.trim().replace(/;$/, "")}\n))()`
    //   if (expression.length <= Browser.MAX_TEXT && compiles(expression)) return expression
    //   const body = `(async () => {\n${script}\n})()`
    //   return body.length <= Browser.MAX_TEXT && compiles(body) ? body : script
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"other waits hold one command on the tab until they settle.
  const wait = Effect.fn("BrowserTools.wait")(function* (tabID: Browser.TabID, plan: WaitPlan, tool: Tool.Context) {
    const started = yield* Clock.currentTimeMillis
    const current = connection
      .target(tool.sessionID, { type: "tabs.focus", tabID })
      .pipe(
        Effect.flatMap((target) =>
          target.tab
            ? Effect.succeed(target.tab)
            : Effect.fail(new Tool.Error({ message: "Browser tab is unavailable. Call browser.tabs.list({})." })),
        ),
      )
    const finish = (tab: Browser.Tab, met: boolean, observed?: string) =>
      Clock.currentTimeMillis.pipe(
        Effect.flatMap((now) =>
          modelResult(
            {
              ...tab,
              met,
              waited: plan.waited,
              elapsedMs: now - started,
              ...(observed === undefined ? {} : { observed }),
            },
            [], [],
          ),
        ),
      )
    const deadline = started + plan.timeoutMs

    if (plan.kind !== "element") {
      const action: WaitAction = plan.kind === "desktop" ? plan.action : { type: "wait", tabID, condition: plan.kind, ...(plan.kind === "url" ? { url: plan.url } : {}), timeoutMs: Math.max(1, plan.timeoutMs) }
      const target = yield* connection.target(tool.sessionID, action)
      return yield* target.request([]).pipe(
        Effect.flatMap((response) => Effect.fromResult(decodeResult({ name: "wait", output: Browser.Tab }, response))),
        Effect.flatMap((tab) => finish(tab, true)),
        Effect.catchIf(
          (error) => failureCode(error) === Browser.FailureCode.unmet,
          () => Effect.flatMap(current, (tab) => finish(tab, false, plan.kind === "url" ? `The address was ${tab.url} after ${plan.timeoutMs} ms.` : unmet(action))),
        ),
      )
    }

    const probe: Browser.Action =
      "ref" in plan.element
        ? { type: "evaluate", tabID, ref: plan.element.ref, script: refVisibility }
        : {
            type: "evaluate",
            tabID,
            ...(plan.frameID === undefined ? {} : { frameID: plan.frameID }),
            script: selectorVisibility(plan.element.selector),
          }
    // No count yet: the page is navigating, or it did not answer in time.
    const unanswered = Effect.map(current, (tab): Seen => ({ tab, count: undefined, visible: undefined }))
    const observe = connection.target(tool.sessionID, probe).pipe(
      Effect.flatMap((target) => target.request([])),
      Effect.flatMap((response) => Effect.fromResult(decodeResult({ name: "wait", output: Visibility }, response))),
      Effect.map((seen): Seen => ({ tab: seen.tab, count: seen.value.count, visible: seen.value.visible })),
      // A navigation between checks is not an answer yet; a ref whose element left the page is gone.
      Effect.catchIf(
        (error) =>
          failureCode(error) === Browser.FailureCode.documentChanged ||
          (plan.gone && failureCode(error) === Browser.FailureCode.staleRef),
        (error) =>
          failureCode(error) === Browser.FailureCode.staleRef
            ? Effect.map(current, (tab): Seen => ({ tab, count: 0, visible: 0 }))
            : unanswered,
      ),
    )
    const result = yield* until(
      observe,
      (seen) => seen.visible !== undefined && (plan.gone ? seen.visible === 0 : seen.visible > 0),
      deadline,
      unanswered,
    )
    const name = "ref" in plan.element ? `ref ${plan.element.ref}` : `"${plan.element.selector}"`
    return yield* finish(
      result.seen.tab,
      result.met,
      result.met
        ? undefined
        : result.seen.count === undefined
          ? `The page was still navigating, or too busy to answer, after ${plan.timeoutMs} ms.`
          : `${result.seen.count} element(s) matched ${name}, ${result.seen.visible} visible, after ${plan.timeoutMs} ms.`,
    )
  })

  // Send the exact workspace entry we checked, not the unverified input (which might be a line link).
  const previewable = Effect.fn("BrowserTools.previewable")(function* (input: string, call: string, tool: Tool.Context) {
    // tabs.list shows a remote server's file as workspace://<session>/<path>. Another session's address names nothing here.
    const path = /^workspace:/i.test(input.trim()) ? remotePath(input.trim(), workspacePrefix(tool.sessionID)) : input
    const located = path === undefined ? undefined : yield* BrowserFiles.locate(path, ctx.location.directory, absolute => BrowserFiles.authorize(ctx, tool, "read", [absolute]))
    if (located && "invalid" in located) return yield* new Tool.Error({ metadata: { code: "invalid_path" }, message: "This path is not a valid workspace filename on the server." })
    if (!located || "outside" in located)
      return yield* new Tool.Error({ metadata: { code: "outside_workspace" }, message: `${call} cannot show a file outside this session's workspace. Choose a file inside the workspace.` })
    if (located.directory)
      return yield* new Tool.Error({
        metadata: { code: "is_directory" },
        message: `${located.absolute} is a folder. ${call} shows one file: pass the path of a file in it.`,
      })
    if (!located.found)
      return yield* new Tool.Error({
        metadata: { code: "file_not_found" },
        message: `${call} found no file at ${located.absolute}. Paths are on the server, relative to the workspace (${ctx.location.directory}) or absolute. Check the path, for example with glob, then call ${call} again.`,
      })
    return relative(ctx.location.directory, located.absolute).split(sep).join("/")
  })

  // The path forms of tabs.open and navigate. The server checks the file; the desktop shows it.
  const show = Effect.fn("BrowserTools.show")(function* (action: FileAction, entry: "tabs.open" | "navigate", tool: Tool.Context) {
    const call = `browser.${entry}`
    if (ctx.location.workspaceID) return yield* new Tool.Error({ message: `${call} shows a workspace file only when the wo"#;
