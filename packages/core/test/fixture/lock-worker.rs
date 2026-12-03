//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/lock-worker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { spawn } from "child_process"
//   import path from "path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn runLockWorker(_entrypoint: String, _payload: String) {
    // return new Promise<{ code: number; stdout: Buffer; stderr: Buffer }>((resolve) => {
    //     const proc = spawn(process.execPath, [entrypoint, JSON.stringify(payload)], { cwd: root })
    //     const stdout: Buffer[] = []
    //     const stderr: Buffer[] = []
    //     proc.stdout?.on("data", (data) => stdout.push(Buffer.from(data)))
    //     proc.stderr?.on("data", (data) => stderr.push(Buffer.from(data)))
    //     proc.on("close", (code) => {
    //       resolve({ code: code ?? 1, stdout: Buffer.concat(stdout), stderr: Buffer.concat(stderr) })
    //     })
    //   })
}
pub fn spawnLockWorker(_entrypoint: String, _payload: String) {
    // return spawn(process.execPath, [entrypoint, JSON.stringify(payload)], {
    //     cwd: root,
    //     stdio: ["ignore", "pipe", "pipe"],
    //   })
}
// Original TypeScript signature (async in the original).
pub fn stopLockWorker(_proc: String /* ReturnType<typeof spawnLockWorker> */) {
    // if (proc.exitCode !== null || proc.signalCode !== null) return
    //
    //   const closed = new Promise<void>((resolve) => proc.once("close", () => resolve()))
    //   if (process.platform !== "win32" || !proc.pid) {
    //     proc.kill()
    //     await closed
    //     return
    //   }
    //
    //   await new Promise<void>((resolve) => {
    //     const killProc = spawn("taskkill", ["/pid", String(proc.pid), "/T", "/F"])
    //     killProc.on("close", () => {
    //       proc.kill()
    //       resolve()
    //     })
    //   })
    //   await closed
}
// Original TypeScript signature (async in the original).
pub fn waitForFile(_file: String, _timeout___3_000: String) {
    // const stop = Date.now() + timeout
    //   while (Date.now() < stop) {
    //     if (await Bun.file(file).exists()) return
    //     await Bun.sleep(20)
    //   }
    //   throw new Error(`Timed out waiting for file: ${file}`)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const root = path.join(import.meta.dir, "../..")"#;
