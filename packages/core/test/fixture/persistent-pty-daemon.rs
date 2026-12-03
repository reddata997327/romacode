//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/persistent-pty-daemon.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { appendFileSync, rmSync, writeFileSync } from "node:fs"
//   import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises"
//   import net from "node:net"
//   import os from "node:os"
//   import path from "node:path"
//   import { Effect } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const pong_SOURCE: &str = r#"{ type: "pong", instance_id: "test", pid: process.pid, protocol: 9, features: [] }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn temporaryDirectory() {
    // return Effect.acquireRelease(
    //     Effect.promise(() => mkdtemp(path.join(os.tmpdir(), "romacode-pty-test-"))),
    //     (directory) => Effect.promise(() => rm(directory, { recursive: true, force: true })),
    //   )
}
pub fn listen(_socketPath: String, _handle________socket__net_Socket______request__Record_string__unknown_______token__string_________object___undefined___Promise_object___undefined_: String) {
    // return Effect.acquireRelease(
    //     Effect.promise(async () => {
    //       const sockets = new Set<net.Socket>()
    //       const server = net.createServer((socket) => {
    //         sockets.add(socket)
    //         // A client may close its end (an interrupted wait) just before a reply is written.
    //         socket.on("error", () => {})
    //         socket.once("close", () => sockets.delete(socket))
    //         // The ownership connection stays open for later requests, such as handoff preparation, like the real daemon's.
    //         let owner = false
    //         const serve = (): Promise<void> =>
    //           readRequest(socket).then((envelope) => {
    //             const owning = envelope.request.op === "own"
    //             if (owning) owner = true
    //             const response = owning ? { type: "owned" } : handle(socket, envelope.request, envelope.token)
    //             return Promise.resolve(response).then((response) => {
    //               if (response) socket.write(frame(response))
    //               if (owner) return serve()
    //             })
    //           })
    //         void serve().catch(() => socket.destroy())
    //       })
    //       await new Promise<void>((resolve, reject) => {
    //         server.once("error", reject)
    //         server.listen(socketPath, resolve)
    //       })
    //       return {
    //         close: () => {
    //           sockets.forEach((socket) => socket.destroy())
    //           return close(server)
    //         },
    //       }
    //     }),
    //     (server) => Effect.promise(server.close),
    //   )
    // }
    //
    // function readRequest(socket: net.Socket) {
    //   return new Promise<Buffer>((resolve, reject) => {
    //     let pending = Buffer.alloc(0)
    //     const cleanup = () => {
    //       socket.off("data", onData)
    //       socket.off("end", onEnd)
    //       socket.off("error", onError)
    //     }
    //     const onData = (value: Buffer) => {
    //       pending = Buffer.concat([pending, value])
    //       if (pending.length < 4) return
    //       const length = pending.readUInt32BE(0)
    //       if (pending.length < length + 4) return
    //       cleanup()
    //       resolve(pending.subarray(4, length + 4))
    //     }
    //     const onEnd = () => {
    //       cleanup()
    //       reject(new Error("connection closed before request"))
    //     }
    //     const onError = (error: Error) => {
    //       cleanup()
    //       reject(error)
    // // ... (truncated 35 lines)
}
pub fn frame(_value: String) {
    // const payload = Buffer.from(JSON.stringify(value))
    //   const output = Buffer.allocUnsafe(payload.length + 4)
    //   output.writeUInt32BE(payload.length)
    //   payload.copy(output, 4)
    //   return output
}
pub fn writeRegistration(_directory: String, _socket: String, _instance____test_: String, _token____test_: String) {
    // return writeFile(
    //     path.join(directory, "service.json"),
    //     JSON.stringify({ instance_id: instance, pid: process.pid, protocol: 9, socket, token, features: [] }),
    //   )
}
pub const fakeDaemon_SOURCE: &str = r#"Effect.fn(function* () {
  const base = yield* temporaryDirectory()
  const root = path.join(base, "root")
  const directory = path.join(root, "inherited")
  const socket = path.join(base, "daemon.sock")
  const processes: Process[] = []
  const waiters = new Map<number, net.Socket[]>()
  const failTerminate = new Set<string>()
  const trap = new Set<number>()
  const failCreate = { message: undefined as string | undefined }
  // How long a prepared handoff's ticket stays valid.
  const handoffTTL = { ms: 60_000 }
  // While set, `create_pipe` answers only once it resolves, like a daemon slow to start a command.
  const holdCreate: { until?: Promise<void> } = {}
  // While set, `list` answers only once it resolves, like a busy daemon.
  const holdList: { until?: Promise<void> } = {}
  const ops: string[] = []
  const requests: Record<string, unknown>[] = []
  let nextID = 1

  const find = (id: unknown) => processes.find((item) => item.id === id)
  const exit = (id: number, exitCode: number | null, signal?: string) => {
    const found = find(id)
    if (!found || found.lifecycle.status !== "running") return
    found.lifecycle = { status: "exited", exit_code: exitCode, signal }
    found.exited_at = Date.now()
    const reply = exited(found)
    waiters.get(id)?.forEach((connection) => connection.end(frame(reply)))
    waiters.delete(id)
  }

  // Appends to the output file and counts it, as the daemon's reader does"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Process).
pub fn terminal(_id: f64, _groupID____ses_test_: String) {
    // return {
    //     id,
    //     mode: "pty",
    //     pid: null,
    //     command: ["test"],
    //     cwd: "/tmp",
    //     group_id: groupID,
    //     lifecycle: { status: "running" },
    //     output_head: 0,
    //     output_tail: 0,
    //     started_at: Date.now(),
    //     exited_at: null,
    //     pty: { title: "test", user_title: null, foreground_process: null, cols: 80, rows: 24 },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ing until `exit` or a signal ends them (SIGTERM spares those in `trap`), and
// write only what `output` gives them.
 after `fail`, the file stops growing.
  const output = (id: number, text: string) => {
    const found = find(id)
    if (!found?.pipe) return
    if (found.pipe.output_error === undefined) {
      appendFileSync(found.pipe.output_path, text)
      found.pipe.output_lines += text.split("\n").length - 1
    }
    found.output_tail += Buffer.byteLength(text)
  }
  // The daemon going away under a waiting server: the wait connection closes without a reply.
  const drop = (id: number) => {
    waiters.get(id)?.forEach((connection) => connection.destroy())
    waiters.delete(id)
  }
  const fail = (id: number, message: string) => {
    const found = find(id)
    if (found?.pipe) found.pipe.output_error = message
  }

  yield* listen(socket, (connection, request) => {
    ops.push(String(request.op))
    requests.push(request)
    if (request.op === "ping") return pong
    if (request.op === "list") {
      const list = () => ({ type: "processes", processes: processes.filter((item) => item.mode === request.mode) })
      return holdList.until ? holdList.until.then(list) : list()
    }
    if (request.op === "get") {
      const found = find(request.id)
      if (!found) return { type: "error", message: `terminal ${String(request.id)} not found` }
      return { type: "process", process: found }
    }
    if (request.op === "create_pty") {
      const created = terminal(nextID++, String(request.group_id))
      processes.push(created)
      return { type: "created", process: created }
    }
    if (request.op === "create_pipe") {
      if (typeof request.cwd !== "string" || !path.isAbsolute(request.cwd))
        return { type: "error", message: "cwd must be absolute" }
      if (failCreate.message !== undefined) return { type: "error", message: failCreate.message }
      const create = () => {
        const created = pipe(nextID++, request)
        writeFileSync(String(request.output_path), "")
        processes.push(created)
        return { type: "created", process: created }
      }
      return holdCreate.until ? holdCreate.until.then(create) : create()
    }
    if (request.op === "control") return { type: "ok" }
    // Unregisters, so the server sees it stopped; it keeps serving connections already open.
    if (request.op === "shutdown") {
      rmSync(path.join(directory, "service.json"), { force: true })
      return { type: "ok" }
    }
    if (request.op === "prepare_handoff")
      return { type: "handoff", ticket: "next", expires_at: Date.now() + handoffTTL.ms }
    if (request.op === "rename") {
      const found = find(request.id)
      if (!found?.pty) return { type: "error", message: "terminal not found" }
      found.pty.user_title = typeof request.title === "string" && request.title !== "" ? request.title : null
      found.pty.title = found.pty.user_title ?? "test"
      return { type: "ok" }
    }
    if (request.op === "wait") {
      const found = find(request.id)
      if (!found?.pipe) return { type: "error", message: `terminal ${String(request.id)} not found` }
      if (found.lifecycle.status !== "running") return exited(found)
      waiters.set(found.id, [...(waiters.get(found.id) ?? []), connection])
      connection.once("close", () =>
        waiters.set(
          found.id,
          (waiters.get(found.id) ?? []).filter((waiter) => waiter !== connection),
        ),
      )
      return undefined
    }
    if (request.op === "signal") {
      const found = find(request.id)
      if (!found?.pipe) return { type: "error", message: `terminal ${String(request.id)} not found` }
      if (request.signal !== "SIGTERM" || !trap.has(found.id)) exit(found.id, null, String(request.signal))
      return { type: "ok" }
    }
    if (request.op === "set_metadata") {
      const found = find(request.id)
      if (!found?.pipe || !isRecord(request.metadata))
        return { type: "error", message: `terminal ${String(request.id)} not found` }
      found.pipe.metadata = request.metadata
      return { type: "ok" }
    }
    if (request.op === "terminate") {
      if (failTerminate.has(`pty_persistent_${request.id}`)) return { type: "error", message: "terminate failed" }
      const index = processes.findIndex((item) => item.id === request.id)
      if (index === -1) return { type: "error", message: `terminal ${String(request.id)} not found` }
      const [removed] = processes.splice(index, 1)
      waiters.get(removed.id)?.forEach((waiter) => waiter.end(frame({ type: "error", message: "terminated" })))
      waiters.delete(removed.id)
      return { type: "ok" }
    }
    return { type: "error", message: `unsupported request: ${String(request.op)}` }
  })
  yield* Effect.promise(async () => {
    await mkdir(directory, { recursive: true })
    await writeRegistration(directory, socket)
  })
  return {
    failTerminate,
    failCreate,
    holdCreate,
    holdList,
    handoffTTL,
    trap,
    ops,
    requests,
    exit,
    output,
    fail,
    drop,
    processes,
    waiters: (id: number) => waiters.get(id)?.length ?? 0,
    options: {
      root,
      handoff: { directory, instanceID: "test", ticket: "ticket", expiresAt: Date.now() + 60_000 },
    },
  }
})



function pipe(id: number, request: Record<string, unknown>): Process {
  return {
    id,
    mode: "pipe",
    pid: 1_000 + id,
    command: [String(request.program), ...(Array.isArray(request.args) ? request.args.map(String) : [])],
    cwd: String(request.cwd),
    group_id: String(request.group_id),
    lifecycle: { status: "running" },
    output_head: 0,
    output_tail: 0,
    started_at: Date.now(),
    exited_at: null,
    pipe: {
      output_path: String(request.output_path),
      output_lines: 0,
      metadata: isRecord(request.metadata) ? request.metadata : {},
    },
  }
}

function exited(process: Process) {
  return {
    type: "exited",
    exit_code: process.lifecycle.exit_code ?"#;
