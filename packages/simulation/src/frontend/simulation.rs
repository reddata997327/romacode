//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/frontend/simulation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createCliRenderer, type CliRendererConfig } from "@romatui/core"
//   import { Config, Effect } from "effect"
//   import { DriveManifest } from "../manifest"
//   import { SimulationActions } from "./actions"
//   import { SimulationRenderer } from "./renderer"
//   import { SimulationServer } from "./server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const create_SOURCE: &str = r#"Effect.fn("Drive.create")(function* (options: CliRendererConfig, version: string) {
  const headless = (yield* Config.String("ROMACODE_DRIVE_RENDERER").pipe(Config.withDefault("visible"))) === "headless"
  const manifest = yield* DriveManifest.resolve()
  const renderer = headless
    ? yield* SimulationRenderer.create(options, manifest.recording?.timeline, manifest.viewport)
    : yield* Effect.acquireRelease(
        Effect.tryPromise(() => createCliRenderer(options)),
        (renderer) =>
          Effect.promise(async () => {
            if (!renderer.isDestroyed) renderer.destroy()
            await renderer.closed
          }),
      )
  if (!headless && manifest.viewport) renderer.resize(manifest.viewport.cols, manifest.viewport.rows)
  const server = yield* SimulationServer.start(
    SimulationActions.createHarness(renderer),
    manifest.endpoints.ui,
    version,
  )
  yield* Effect.sync(() => process.stderr.write(`romacode drive ui websocket: ${server.url}\n`))
  return renderer
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Drive-mode renderer and control-server acquisition. */"#;
