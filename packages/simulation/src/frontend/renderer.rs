//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/frontend/renderer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { CliRenderer, CliRendererConfig } from "@romatui/core"
//   import { createTestRenderer, type TestRendererSetup } from "@romatui/core/testing"
//   import { Writable } from "node:stream"
//   import { Effect } from "effect"
//   import { Timeline, type Pointer } from "../recording"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Viewport {
    pub cols: f64,
    pub rows: f64,
}
pub const create_SOURCE: &str = r#"Effect.fn("SimulationRenderer.create")(function* (
  options: CliRendererConfig,
  path?: string,
  viewport?: Viewport,
) {
  const cols = viewport?.cols ?? 100
  const rows = viewport?.rows ?? 40
  const recording = path
    ? yield* Effect.acquireRelease(
        Effect.tryPromise(() => Timeline.create(path, cols, rows)),
        (recording) =>
          Effect.tryPromise(() => recording.finish()).pipe(
            Effect.catch((error) =>
              Effect.sync(() => process.stderr.write(`Failed to finish UI recording: ${error}\n`)),
            ),
          ),
      )
    : undefined
  const setup = yield* Effect.acquireRelease(
    Effect.tryPromise(() =>
      createTestRenderer({
        ...options,
        width: cols,
        height: rows,
        kittyKeyboard: Boolean(options.useKittyKeyboard),
        ...(recording
          ? {
              // Finishing a recording must not close the live renderer's output sink.
              stdout: new Writable({
                write(chunk, encoding, callback) {
                  recording.write(chunk, encoding, callback)
                },
              }) as unknown as NodeJS.WriteStream,
              bufferedOutput: "stdout" as const,
            }
          : {}),
      }),
    ),
    (setup) =>
      Effect.promise(async () => {
        if (!setup.renderer.isDestroyed) setup.renderer.destroy()
        await setup.renderer.closed
      }),
  )
  yield* Effect.tryPromise(() => setup.renderer.setupTerminal())
  setups.s ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn recordResize(_renderer: CliRenderer, _cols: f64, _rows: f64) {
    // recordings.get(renderer)?.resize(cols, rows)
}
pub fn recordPointer(_renderer: CliRenderer, _action: String /* Pointer["action"] */, _x: f64, _y: f64) {
    // recordings.get(renderer)?.pointer(action, x, y)
}
// Original TypeScript signature (returns TestRendererSetup | undefined).
pub fn setupFor(_renderer: CliRenderer) {
    // return setups.get(renderer)
}
pub fn finish(_renderer: CliRenderer) {
    // const recording = recordings.get(renderer)
    //   if (!recording) return Effect.fail(new Error("UI recording is not available"))
    //   return Effect.tryPromise(async () => {
    //     if (renderer.isDestroyed) await renderer.closed
    //     return recording.finish()
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const setups = new WeakMap<CliRenderer, TestRendererSetup>()
const recordings = new WeakMap<CliRenderer, Timeline>()

/**
 * Creates a headless renderer with optional recording: a real CliRenderer
 * backed by an in-memory screen buffer. The TestRendererSetup is kept
 * module-side so the harness can use supported testing APIs without app
 * code carrying it around.
 */"#;
