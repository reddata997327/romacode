//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/test/egress-connect.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { EgressPolicy } from "../src/egress-policy.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("falls back to the reachable verified address without a second DNS lookup", async () => {
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("preview") })
  const lookups: string[] = []
  const policy = EgressPolicy.makePolicy({
    resolve: async (host) => {
      lookups.push(host)
      return [
        { address: "::1", family: 6 },
        { address: "127.0.0.1", family: 4 },
      ]
    },
  })
  try {
    const target = { host: "preview.example.invalid", port: Number(server.url.port) }
    policy.grant(target.host, target.port)
    const socket = await EgressPolicy.resolveAndConnect(target, policy)
    try {
      expect(socket.remoteAddress).toBe("127.0.0.1")
      expect(lookups).toEqual([target.host])
    } finally {
      socket.destroy()
    }
  } finally {
    await server.stop(true)
  }
})"#;
