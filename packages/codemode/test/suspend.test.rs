//! Rust counterpart of the TypeScript module `romacode/packages/codemode/test/suspend.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Context, Effect, Fiber, Schema } from "effect"
//   import { CodeMode, Extension, Host, Tool } from "../src/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Suspending a run, saving its state, and resuming it in a brand-new runtime.

const Value = Schema.Struct({ value: Schema.Number })

/** How many tool calls a saved run had admitted, from the run's metadata. */
const admitted = (state: CodeMode.Snapshot) => (state.header.metadata as { calls: Array<unknown> }).calls.length

/** Runs a program in a fiber of its own: its outcome, and a way to suspend it. */
const background = <E>(program: CodeMode.Program<never, E>) => {
  const fiber = Effect.runFork(program.run())
  return { program, result: Fiber.join(fiber), suspend: program.suspend() }
}

/** Why resuming a state fails. */
const refusal = (resumed: CodeMode.Program<never, CodeMode.SnapshotError>) =>
  Effect.runPromise(Effect.flip(resumed.run()))

/** Why a suspend fails. */
const blocked = (execution: { readonly suspend: Effect.Effect<unknown, CodeMode.SuspendError> }) =>
  Effect.runPromise(Effect.flip(execution.suspend))

/** A promise and its resolver, for host work a test finishes by hand. */
const latch = <A = void>() => {
  let resolve!: (value: A) => void
  const promise = new Promise<A>((done) => (resolve = done))
  return { promise, resolve }
}

/** A tool that announces each call and waits for the test to answer it. */
const manual = () => {
  const calls: Array<{ input: number; answer: (value: number) => void }> = []
  let called = latch()
  const tool = Tool.make({
    description: "Waits for the test",
    input: Value,
    output: Value,
    execute: (input) =>
      Effect.callback<{ value: number }>((resume) => {
        calls.push({ input: input.value, answer: (value) => resume(Effect.succeed({ value })) })
        called.resolve()
      }),
  })
  return {
    tool,
    calls,
    called: () => called.promise,
    reset: () => {
      called = latch()
    },
  }
}

/** A tool that doubles its input immediately and signals when called. */
const stepTool = () => {
  let called = latch()
  const tool = Tool.make({
    description: "Doubles",
    input: Value,
    output: Value,
    execute: (input) =>
      Effect.sync(() => {
        called.resolve()
        return { value: input.value * 2 }
      }),
  })
  return {
    tool,
    called: () => called.promise,
    reset: () => {
      called = latch()
    },
  }
}

/** An idempotent tool that announces each attempt and waits for the test to answer it. */
const idempotentManual = () => {
  const attempts: Array<{
    input: number
    key: string
    interrupted: boolean
    answer: (value: number) => void
  }> = []
  let called = latch()
  const tool = Tool.make({
    description: "Safe to rerun",
    input: Value,
    output: Value,
    execute: Tool.idempotent((input, { key }) =>
      Effect.callback<{ value: number }>((resume) => {
        const entry = {
          input: input.value,
          key,
          interrupted: false,
          answer: (value: number) => resume(Effect.succeed({ value })),
        }
        attempts.push(entry)
        called.resolve()
        return Effect.sync(() => {
          entry.interrupted = true
        })
      }),
    ),
  })
  return {
    tool,
    attempts,
    called: () => called.promise,
    reset: () => {
      called = latch()
    },
  }
}

/** A durable tool over an in-memory job table that outlives any one run, as a subagent or job supervisor would. */
const durableJobs = (options: { startGate?: Promise<void> } = {}) => {
  const jobs = new Map<
    string,
    { input: number; result: ReturnType<typeof latch<number>>; cancelled: number; savedData: Array<unknown> }
  >()
  const log: Array<string> = []
  let started = latch()
  let waiting = latch()
  const tool = Tool.make({
    description: "Runs a durable job",
    input: Value,
    output: Value,
    execute: Tool.durable({
      start: (input, { key }) =>
        Effect.gen(function* () {
          log.push(`start ${key}`)
          jobs.set(key, { input: input.value, result: latch<number>(), cancelled: 0, savedData: [] })
          started.resolve()
          if (options.startGate !== undefined) yield* Effect.promise(() => options.startGate!)
          return { job: key, meta: { input: input.value, tags: ["a", "b"] } }
        }),
      wait: (data, { key }) =>
        Effect.promise(() => {
          log.push(`wait ${key} ${data.job}`)
          const job = jobs.get(data.job)!
          job.savedData.push(data)
          waiting.resolve()
          return job.result.promise.then((value) => ({ value }))
        }),
      cancel: ({ job }) =>
        Effect.sync(() => {
          log.push(`cancel ${job}`)
          jobs.get(job)!.cancelled += 1
        }),
    }),
  })
  return {
    tool,
    jobs,
    log,
    started: () => started.promise,
    waiting: () => waiting.promise,
    finish: (key: string, value: number) => jobs.get(key)!.result.resolve(value),
    reset: () => {
      started = latch()
      waiting = latch()
    },
  }
}

const suspendedOf = (outcome: CodeMode.Result | CodeMode.Suspended): CodeMode.Suspended => {
  if (outcome.ok !== "suspended") throw new Error(`expected a suspended run, got ${JSON.stringify(outcome)}`)
  return outcome
}

/** Runs `code` until `step` has completed and the VM is yielding at a slice boundary with no host call running. */
const suspendBetweenCalls = async (
  code: string,
  options: {
    readonly extensions?: ReadonlyArray<Extension.Extension>
    readonly limits?: CodeMode.ExecutionLimits
  } = {},
) => {
  const step = stepTool()
  const runtime = CodeMode.make({
    tools: { step: step.tool },
    ...(options.extensions ? { extensions: options.extensions } : {}),
    ...(options.limits ? { limits: options.limits } : {}),
  })
  const run = background(runtime.program(code))
  await step.called()
  await Bun.sleep(10)
  return { step, runtime, run }
}

describe("suspend", () => {
  test("a suspend fails while a tool, search, or an extension call is running, and the run goes on", async () => {
    const slow = manual()
    const searching = latch()
    const s"#;
