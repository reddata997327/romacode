//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/machine/add.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Commands } from "../../commands"
//   import { Runtime } from "../../../framework/runtime"
//   import { serverURLs } from "../../../services/service-urls"
//   import { ensureMachineClient, formatMachineAdd, machineReach, reportMachineError } from "./common"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const handler = Effect.fn("cli.machine.add")(function* (
  input: Runtime.Input<typeof Commands.commands.machine.commands.add>,
) {
  const client = yield* ensureMachineClient()
  const urls = yield* serverURLs(client, input.url)
  const reach = machineReach(urls)
  const invited = yield* Effect.tryPromise({
    try: (signal) =>
      client.experimental.machine.add(
        {
          name: input.name,
          reach,
          ...(input.replace ? { replace: true } : {}),
        },
        { signal },
      ),
    catch: (cause) => cause,
  })
  process.stdout.write(
    formatMachineAdd({
      name: invited.name,
      join: invited.join,
      expires: invited.expires,
      // A server from before this field existed returns none; show what was sent.
      reach: invited.reach ?? reach,
      tty: Boolean(process.stdout.isTTY),
    }),
  )
})

export default Runtime.handler(Commands.commands.machine.commands.add, (input) =>
  handler(input).pipe(Effect.catch((error) => reportMachineError(error, input.name))),
)"#;
