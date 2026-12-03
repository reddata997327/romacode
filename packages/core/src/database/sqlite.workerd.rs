//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/sqlite.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Deferred, Effect, Exit, Layer, Semaphore, Stream } from "effect"
//   import { Reactivity } from "effect/reactivity"
//   import { SqlClient, Statement } from "effect/sql"
//   import type { Connection } from "effect/sql/SqlConnection"
//   import { classifySqliteError, SqlError, UnknownError } from "effect/sql/SqlError"
//   import type { NativeTransactionSqlClient } from "./drizzle/effect-sqlite/session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SqlStorage = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DurableObjectStorage {
    pub sql: SqlStorage,
}
pub const sqliteLayer_SOURCE: &str = r#"(config: Config): Layer.Layer<SqlClient.SqlClient> =>
  config.storage
    ? Layer.effect(SqlClient.SqlClient, make(config)).pipe(Layer.provide(Reactivity.layer))
    : Layer.effect(
        SqlClient.SqlClient,
        Effect.die(
          new Error(
            "workerd sqlite cannot open a database from a path"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resultCode_SOURCE: &str = r#"(_cause: unknown): number | undefined => undefined"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ATTR_DB_SYSTEM_NAME = "db.system.name"

// Minimal structural types for the Durable Object storage API so this adapter
// does not depend on @cloudflare/workers-types (whose ambient globals conflict
// with @types/bun). Shapes match the SqlStorage and DurableObjectStorage docs.
type SqlStorageValue = ArrayBuffer | string | number | null

interface SqlStorageCursor {
  readonly columnNames: Array<string>
  raw(): IterableIterator<Array<SqlStorageValue>>
  toArray(): Array<Record<string, SqlStorageValue>>
}





interface Config {
  readonly storage: DurableObjectStorage
}

// sql.exec() rejects BEGIN/COMMIT/SAVEPOINT, so SqlClient.make's default
// transaction SQL can never run. withTransaction is replaced below with a
// DurableObjectStorage.transaction-backed implementation; this service only
// tracks the active transaction connection for statements and nesting checks.
const WorkerdTransaction = Context.Service<SqlClient.TransactionConnection, SqlClient.TransactionConnection.Service>(
  "@romacode/core/database/SqliteWorkerdTransaction",
)

const transactionError = (message: string) =>
  new SqlError({
    reason: new UnknownError({ cause: new Error(message), message, operation: "transaction" }),
  })

const toTransactionError = (cause: unknown) =>
  new SqlError({
    reason: classifySqliteError(cause, { message: "Failed transaction", operation: "transaction" }),
  })

interface TransactionHandle {
  readonly txn: { rollback(): void }
  readonly resolve: () => void
  readonly reject: (cause: unknown) => void
}

const rollbackHandle = (handle: TransactionHandle) => {
  try {
    handle.txn.rollback()
    handle.resolve()
  } catch (cause) {
    handle.reject(cause)
  }
}

const makeWithTransaction =
  (
    storage: DurableObjectStorage,
    connection: Connection,
    semaphore: Semaphore.Semaphore,
  ): SqlClient.SqlClient["withTransaction"] =>
  <A, E, R>(effect: Effect.Effect<A, E, R>): Effect.Effect<A, E | SqlError, R> =>
    Effect.withFiber((fiber) => {
      const services = fiber.context
      if (Context.getOption(services, WorkerdTransaction)._tag === "Some")
        return Effect.fail(
          transactionError("Nested transactions are not supported by Cloudflare Durable Object SQLite storage"),
        )
      const effectWithTxn = Effect.provideContext(
        effect,
        Context.add(services, WorkerdTransaction, [connection, 0] as const),
      )
      return semaphore.withPermits(1)(
        Effect.uninterruptibleMask((restore) =>
          Effect.gen(function* () {
            const started = yield* Deferred.make<TransactionHandle, SqlError>()
            const state: { cancelled: boolean; opened?: TransactionHandle } = { cancelled: false }
            const start = () => {
              try {
                return storage.transaction(
                  (txn) =>
                    new Promise<void>((resolve, reject) => {
                      if (state.cancelled) return resolve()
                      state.opened = { txn, resolve, reject }
                      Deferred.doneUnsafe(started, Exit.succeed(state.opened))
                    }),
                )
              } catch (cause) {
                return Promise.reject(cause)
              }
            }
            // Attach a single settlement handler so commit/rollback rejections never escape unhandled.
            const settled = start().then(
              () => undefined,
              (cause) => {
                const error = toTransactionError(cause)
                Deferred.doneUnsafe(started, Exit.fail(error))
                return error
              },
            )

            const handle = yield* restore(Deferred.await(started)).pipe(
              Effect.onInterrupt(() =>
                Effect.suspend(() => {
                  state.cancelled = true
                  if (state.opened) rollbackHandle(state.opened)
                  return Effect.promise(() => settled)
                }),
              ),
            )

            const exit = yield* Effect.exit(restore(effectWithTxn))
            if (Exit.isFailure(exit)) {
              rollbackHandle(handle)
              yield* Effect.promise(() => settled)
              return yield* exit
            }
            handle.resolve()
            const error = yield* Effect.promise(() => settled)
            if (error) return yield* Effect.fail(error)
            return exit.value
          }),
        ),
      )
    })

const make = (options: Config) =>
  Effect.gen(function* () {
    const native = options.storage
    const compiler = Statement.makeCompilerSqlite()

    // SqlClient.SafeIntegers is ignored: Durable Object SQLite has no bigint
    // mode and always returns integers as numbers. Blobs come back as
    // ArrayBuffer and are normalized to Uint8Array to match the other adapters.
    const normalize = (value: SqlStorageValue) => (value instanceof ArrayBuffer ? new Uint8Array(value) : value)

    const exec = <A>(
      query: string,
      params: ReadonlyArray<unknown>,
      map: (cursor: SqlStorageCursor) => ReadonlyArray<A>,
    ) =>
      Effect.try({
        try: () => map(native.sql.exec(query, ...params)),
        catch: (cause) =>
          new SqlError({
            reason: classifySqliteError(cause, { message: "Failed to execute statement", operation: "execute" }),
          }),
      })

    const run = (query: string, params: ReadonlyArray<unknown>) =>
      exec(query, params, (cursor) => {
        const columns = cursor.columnNames
        return Array.from(cursor.raw(), (row) => {
          const record: Record<string, unknown> = {}
          for (let i = 0; i < columns.length; i++) record[columns[i]] = normalize(row[i])
          return record
        })
      })

    const execute: Connection["execute"] = (query, params, transformRows) =>
      transformRows ? Effect.map(run(query, params), transformRows) : run(query, params)

    const executeValues: Connection["executeValues"] = (query, param"#;
