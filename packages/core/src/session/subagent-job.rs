//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/subagent-job.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer } from "effect"
//   import { Node } from "@romacode/util/effect/app-node"
//   import type { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Job } from "../job.js"
//   import { SessionExecution } from "./execution.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub start: String /* (recovery: Recovery) => Effect.Effect<Job.Info> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub fn start(_jobs: String /* Job.Interface */, _execution: String /* SessionExecution.Interface */, _recovery: Recovery, _notificationID: String /* Job.Background["notificationID"] */) {
    // const id = recovery.childSessionID
    //   return jobs.start({
    //     id,
    //     type: "subagent",
    //     title: recovery.description,
    //     metadata: notificationID === undefined ? {} : undefined,
    //     recovery,
    //     notificationID,
    //     background: true,
    //     run: executi
}
pub const layer_SOURCE: &str = r#"Layer.effect(Service, make)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"Node.makeGlobalNode({
  service: Service,
  layer,
  deps: [SessionExecution.node, Job.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Recovery = Extract<Job.Recovery, { kind: "subagent" }>





n.resume(id).pipe(
      // Only an explicit caller cancel releases the child's claim. A server shutdown
      // interrupts this job but must leave the child resumable on the next start.
      Effect.onInterrupt(() =>
        jobs.isCancelled(id).pipe(Effect.flatMap((cancelled) => (cancelled ? execution.interrupt(id) : Effect.void))),
      ),
      Effect.as(""),
    ),
  })
}

const make = Effect.gen(function* () {
  const execution = yield* SessionExecution.Service
  const jobs = yield* Job.Service
  // Jobs outlive the plugin that launched them. Fork with the global context too, rather
  // than retaining the caller's location.
  const context = yield* Effect.context<never>()

  return Service.of({
    start: (recovery) => start(jobs, execution, recovery).pipe(Effect.setContext(context)),
  })
})"#;
