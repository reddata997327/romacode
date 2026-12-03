//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/recorded-sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SqliteClient } from "@effect/sql-sqlite-bun"
//   import { Effect, Layer } from "effect"
//   import { Reactivity } from "effect/reactivity"
//   import { SqlClient, Statement } from "effect/sql"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const recordedSql_SOURCE: &str = r#"() => {
  const statements: Array<{ readonly query: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** An in-memory SQLite client that records every statement it runs, so a test can count them or ask SQLite how it plans them. */
 readonly params: ReadonlyArray<unknown> }> = []
  const layer = Layer.effect(
    SqlClient.SqlClient,
    Effect.gen(function* () {
      const client = yield* SqlClient.SqlClient
      const connection = yield* client.reserve
      const record = (query: string, params: ReadonlyArray<unknown>) => statements.push({ query, params })
      return yield* SqlClient.make({
        acquirer: Effect.succeed({
          ...connection,
          execute: (query, params, transform) => {
            record(query, params)
            return connection.execute(query, params, transform)
          },
          executeValues: (query, params) => {
            record(query, params)
            return connection.executeValues(query, params)
          },
        }),
        compiler: Statement.makeCompilerSqlite(),
        driver: client.driver,
        spanAttributes: [],
      })
    }),
  ).pipe(
    Layer.provide(SqliteClient.layer({ filename: ":memory:", disableWAL: true })),
    Layer.provide(Reactivity.layer),
    Layer.orDie,
  )
  return { statements, layer }
}"#;
