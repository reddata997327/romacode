//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/io.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Options } from "@anthropic-ai/claude-agent-sdk"
//   import { readdir, stat } from "node:fs/promises"
//   import path from "node:path"
//   import { which } from "../../../../util/which.js"
//   import { ClaudeFork } from "./fork.js"
//   import { ClaudeSDK } from "./sdk.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub spawn: Option<String /* Options["spawnClaudeCodeProcess"] */>,
    pub which: String /* () => string */,
    pub env: String /* () => Record<string, string | undefined> */,
    pub sessionExists: String /* (sessionID: string, configDir?: string) => Promise<boolean> */,
    pub fork: String /* (sessionID: string, messageID: string, configDir?: string) => Prom */,
}
pub const real_SOURCE: &str = r#"{
  which: () => process.env.ROMACODE_CLAUDE_PATH || which("claude") || undefined,
  env: () => process.env,
  sessionExists: async (sessionID, configDir) => {
    if (configDir) {
      // Look for the transcript the way the SDK does. Loading the SDK in a worker for this would slow every resume.
      const projects = path.join(configDir, "projects")
      const folders = await readdir(projects).catch(() => [])
      for (const folder of folders) {
        const file = await stat(path.join(projects, folder, `${sessionID}.jsonl`)).catch(() => undefined)
        if (file && file.size > 0) return true
      }
      return false
    }
    const { getSessionInfo } = await ClaudeSDK.load()
    return (await getSessionInfo(sessionID)) !== undefined
  },
  fork: async (sessionID, messageID, configDir) => {
    if (!configDir) return helpers.fork(sessionID, messageID)
    try {
      return await inFolder(configDir, "fork", [sessionID, messageID])
    } catch (error) {
      // Without the worker, a fresh Claude session replays the history instead.
      if (error instanceof WorkerUnavailableError) return undefined
      throw error
    }
  },
  remove: (sessionID, configDir) =>
    configDir ? inFolder(configDir, "remove", [sessionID]) : helpers.remove(sessionID),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const helpers_SOURCE: &str = r#"{
  fork: ClaudeFork.create,
  remove: async (sessionID: string) => {
    const { deleteSession } = await ClaudeSDK.load()
    await deleteSession(sessionID)
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Everything that reaches outside romacode. Tests swap it for a fake `claude`.
se<ClaudeFork.Result | undefined>
  readonly remove: (sessionID: string, configDir?: string) => Promise<void>
}

class WorkerUnavailableError extends Error {}

type HelperResult<Name extends keyof typeof helpers> = Awaited<ReturnType<(typeof helpers)[Name]>>

// The SDK's session helpers take no folder and read CLAUDE_CONFIG_DIR from process.env. A worker has its own, so they
// see another folder without changing it for other sessions.
async function inFolder<Name extends keyof typeof helpers>(
  configDir: string,
  name: Name,
  args: Parameters<(typeof helpers)[Name]>,
): Promise<HelperResult<Name>> {
  const { Worker } = await import("node:worker_threads")
  const worker = new Worker(new URL("./claude-folder-worker.js", import.meta.url), {
    env: { ...process.env, CLAUDE_CONFIG_DIR: configDir },
    workerData: { name, args },
  })
  return new Promise<HelperResult<Name>>((resolve, reject) => {
    worker.once("message", (reply) => {
      if ("error" in reply) return reject(reply.error)
      resolve(reply.value)
    })
    // The worker reports helper failures as messages, so an error here means it could not start.
    worker.once("error", (cause) =>
      reject(new WorkerUnavailableError("Claude folder worker failed to start", { cause })),
    )
    worker.once("exit", () => reject(new Error(`Claude session helper ${name} exited without a result`)))
  }).finally(() => worker.terminate())
}"#;
