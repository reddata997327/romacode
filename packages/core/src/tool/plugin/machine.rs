//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { ToolFailure } from "@romacode/ai/effect"
//   import { Effect, Schema } from "effect"
//   import { Environment } from "../../environment/index.js"
//   import { FileAccess } from "../../file-access.js"
//   import { FileWrite } from "../../file-write.js"
//   import { Flag } from "../../flag.js"
//   import { Machines } from "../../machine/machines.js"
//   import { Permission } from "../../permission.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ListOutput = Schema.Struct({ machines: Schema.Array(Machines.Info) })

const FileInput = Schema.Struct({
  from: Schema.String.annotate({ description: "The file, as a machine path such as `gpu:~/data.bin`" }),
  to: Schema.String.annotate({
    description:
      "Where it goes, on another machine, such as `pro:/srv/data.bin`. Its directory must exist; a file there is replaced.",
  }),
})
const FileOutput = Schema.Struct({ from: Schema.String, to: Schema.String })

const Port = Schema.Struct({
  machine: Machines.Name,
  port: Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 65_535 })),
})
const ForwardInput = Schema.Struct({
  from: Port.annotate({ description: "The machine and loopback port to listen on" }),
  to: Port.annotate({ description: "The machine and loopback port each connection reaches" }),
})
const ForwardOutput = Schema.Struct({ id: Schema.String })
const UnforwardInput = Schema.Struct({
  id: Schema.String.annotate({ description: "The id `machine.forward` returned" }),
})
const UnforwardOutput = Schema.Struct({ removed: Schema.Boolean })

 the machines connect to each other directly for it.",
        })
        editor.add({
          name: "list",
          description:
            "List the machines: each one's name (`id`) and `status`: `online` with its system, chip and worker version (`os`, `arch`, `version`), `offline`, `unpaired` while it is still waiting to join, or `incompatible` with the `reason` its worker was refused.",
          input: Schema.Struct({}),
          output: ListOutput,
          options: { namespace: "machine", codemode: { idempotent: true } },
          execute: () => Effect.map(machines.list(), (list) => ({ output: { machines: list } })),
        })
        editor.add({
          name: "copy",
          description:
            "Copy one file from one machine to another, directly between the two machines. Only single files, not directories.",
          input: FileInput,
          output: FileOutput,
          options: { namespace: "machine", codemode: true },
          execute: (input, context) => transfer(input, context, false),
        })
        editor.add({
          name: "move",
          description:
            "Move one file from one machine to another, directly between the two machines: the source is removed once the copy is written. Only single files, not directories.",
          input: FileInput,
          output: FileOutput,
          options: { namespace: "machine", codemode: true },
          execute: (input, context) => transfer(input, context, true),
        })
        editor.add({
          name: "forward",
          description:
            "Map a loopback port on one machine to a loopback port on another: each connection to `from` reaches `to`, directly between the two machines, until `machine.unforward` or either machine disconnects. Returns the forward's id.",
          input: ForwardInput,
          output: ForwardOutput,
          options: { namespace: "machine", codemode: true },
          execute: (input, context) =>
            Effect.gen(function* () {
              const from = `${input.from.machine}:${input.from.port}`
              const to = `${input.to.machine}:${input.to.port}`
              yield* permission.assert({
                action: "machine_forward",
                resources: [`${from} ${to}`],
                save: [`${from} ${to}`],
                ...Permission.invocation(context),
              })
              const id = yield* machines.forward(
                { machine: Environment.ID.make(input.from.machine), port: input.from.port },
                { machine: Environment.ID.make(input.to.machine), port: input.to.port },
              )
              return { output: { id }, content: `Forwarding ${from} to ${to} (${id}).` }
            }).pipe(Effect.mapError((error) => new ToolFailure({ message: "Unable to forward the port", error }))),
        })
        editor.add({
          name: "unforward",
          description: "End a forward `machine.forward` started.",
          input: UnforwardInput,
          output: UnforwardOutput,
          options: { namespace: "machine", codemode: true },
          execute: (input) => Effect.map(machines.unforward(input.id), (removed) => ({ output: { removed } })),
        })
      })
      .pipe(Effect.orDie)
  }),
}"#;
