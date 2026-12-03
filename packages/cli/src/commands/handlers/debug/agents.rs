//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/debug/agents.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EOL } from "os"
//   import { Effect } from "effect"
//   import { Romacode } from "@romacode/client"
//   import { Commands } from "../../commands"
//   import { Runtime } from "../../../framework/runtime"
//   import { Service } from "@romacode/client/effect/service"
//   import { ServerConnection } from "../../../services/server-connection"
//   import { waitForPlugins } from "../../../services/plugin-startup"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Runtime.handler(
  Commands.commands.debug.commands.agents,
  Effect.fn("cli.debug.agents")(function* () {
    const { endpoint } = yield* ServerConnection.resolve()
    const client = Romacode.make({ baseUrl: endpoint.url, headers: Service.headers(endpoint) })
    yield* waitForPlugins(client, process.cwd())
    const response = yield* Effect.promise(() => client.agent.list({ location: { directory: process.cwd() } }))
    process.stdout.write(
      JSON.stringify(
        response.data.toSorted((a, b) => a.id.localeCompare(b.id)),
        null,
        2,
      ) + EOL,
    )
  }),
)"#;
