//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/drizzle/sqlite-core/effect/delete.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type * as Effect from "effect/Effect"
//   import { applyEffectWrapper, type QueryEffectHKTBase } from "drizzle-orm/effect-core/query-effect"
//   import { entityKind } from "drizzle-orm/entity"
//   import type { SelectResultFields } from "drizzle-orm/query-builders/select.types"
//   import type { RunnableQuery } from "drizzle-orm/runnable-query"
//   import { SelectionProxyHandler } from "drizzle-orm/selection-proxy"
//   import type { Placeholder, Query, SQL, SQLWrapper } from "drizzle-orm/sql/sql"
//   import type { SQLiteDialect } from "drizzle-orm/sqlite-core/dialect"
//   import type { SQLiteDeleteConfig } from "drizzle-orm/sqlite-core/query-builders/delete"
//   import type { SelectedFieldsFlat } from "drizzle-orm/sqlite-core/query-builders/select.types"
//   import type { PreparedQueryConfig } from "drizzle-orm/sqlite-core/session"
//   import { SQLiteTable } from "drizzle-orm/sqlite-core/table"
//   import { type DrizzleTypeError, type ValueOrArray } from "drizzle-orm/utils"
//   import type { SQLiteColumn } from "drizzle-orm/sqlite-core/columns/common"
//   import { getTableColumnsRuntime, orderSelectedFields } from "../../internal/drizzle-utils.js"
//   import type { SQLiteEffectPreparedQuery, SQLiteEffectSession } from "./session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SQLiteEffectDeleteWithout = String /* TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectDeleteBase<
        T["_"]["table"],
        T["_"]["runResult"],
        T["_"]["returning"],
        TDynamic,
        T["_"]["excludedMethods"] | K,
        T["_"]["effectHKT"]
      >,
      T["_"]["excludedMethods"] | K
    > */; // original: type SQLiteEffectDeleteWithout = TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectDeleteBase<
        T["_"]["table"],
        T["_"]["runResult"],
        T["_"]["returning"],
        TDynamic,
        T["_"]["excludedMethods"] | K,
        T["_"]["effectHKT"]
      >,
      T["_"]["excludedMethods"] | K
    >
pub type SQLiteEffectDeleteReturningAll = String /* SQLiteEffectDeleteWithout<
  SQLiteEffectDeleteBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["table"]["$inferSelect"],
    T["_"]["dynamic"],
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
> */; // original: type SQLiteEffectDeleteReturningAll = SQLiteEffectDeleteWithout<
  SQLiteEffectDeleteBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["table"]["$inferSelect"],
    T["_"]["dynamic"],
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
>
pub type SQLiteEffectDeleteReturning = String /* SQLiteEffectDeleteWithout<
  SQLiteEffectDeleteBase<
    T["_"]["table"],
    T["_"]["runResult"],
    SelectResultFields<TSelectedFields>,
    T["_"]["dynamic"],
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
> */; // original: type SQLiteEffectDeleteReturning = SQLiteEffectDeleteWithout<
  SQLiteEffectDeleteBase<
    T["_"]["table"],
    T["_"]["runResult"],
    SelectResultFields<TSelectedFields>,
    T["_"]["dynamic"],
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
>
pub type SQLiteEffectDeleteExecute = Vec<String /* T["_"]["returning"] extends undefined
  ? T["_"]["runResult"]
  : T["_"]["returning"] */>; // original: type SQLiteEffectDeleteExecute = T["_"]["returning"] extends undefined
  ? T["_"]["runResult"]
  : T["_"]["returning"][]
pub type SQLiteEffectDeletePrepare = String /* T["_"]["effectHKT"],
> = SQLiteEffectPreparedQuery<
  PreparedQueryConfig & {
    run: T["_"]["runResult"]
    all: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".all() cannot be used without .returning()">
      : T["_"]["returning"][]
    get: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".get() cannot be used without .returning()">
      : T["_"]["returning"] | undefined
    values: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".values() cannot be used without .returning()">
      : any[][]
    execute: SQLiteEffectDeleteExecute<T>
  },
  TEffectHKT
> */; // original: type SQLiteEffectDeletePrepare = T["_"]["effectHKT"],
> = SQLiteEffectPreparedQuery<
  PreparedQueryConfig & {
    run: T["_"]["runResult"]
    all: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".all() cannot be used without .returning()">
      : T["_"]["returning"][]
    get: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".get() cannot be used without .returning()">
      : T["_"]["returning"] | undefined
    values: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".values() cannot be used without .returning()">
      : any[][]
    execute: SQLiteEffectDeleteExecute<T>
  },
  TEffectHKT
>
pub type SQLiteEffectDeleteDynamic = String /* SQLiteEffectDelete<
  T["_"]["table"],
  T["_"]["runResult"],
  T["_"]["returning"],
  T["_"]["effectHKT"]
> */; // original: type SQLiteEffectDeleteDynamic = SQLiteEffectDelete<
  T["_"]["table"],
  T["_"]["runResult"],
  T["_"]["returning"],
  T["_"]["effectHKT"]
>
pub type SQLiteEffectDelete = String /* SQLiteTable,
  TRunResult = unknown,
  TReturning extends Record<string, unknown> | undefined = undefined,
  TEffectHKT extends QueryEffectHKTBase = QueryEffectHKTBase,
> = SQLiteEffectDeleteBase<TTable, TRunResult, TReturning, true, never, TEffectHKT> */; // original: type SQLiteEffectDelete = SQLiteTable,
  TRunResult = unknown,
  TReturning extends Record<string, unknown> | undefined = undefined,
  TEffectHKT extends QueryEffectHKTBase = QueryEffectHKTBase,
> = SQLiteEffectDeleteBase<TTable, TRunResult, TReturning, true, never, TEffectHKT>
pub type AnySQLiteEffectDelete = String /* SQLiteEffectDeleteBase<any, any, any, any, any, any> */; // original: type AnySQLiteEffectDelete = SQLiteEffectDeleteBase<any, any, any, any, any, any>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SQLiteEffectDeleteBase {
    pub _: String /* { */,
    pub dialect: String /* "sqlite" */,
    pub table: TTable,
    pub resultType: String /* "async" */,
    pub runResult: TRunResult,
    pub returning: TReturning,
    pub dynamic: TDynamic,
    pub excludedMethods: String /* _TExcludedMethods */,
    pub result: Vec<String /* TReturning extends undefined ? TRunResult : TReturning */>,
    pub effectHKT: TEffectHKT,
}
#[derive(Debug, Clone, Default)]
pub struct SQLiteEffectDeleteBase {
}

impl SQLiteEffectDeleteBase {
    pub fn new(_private_table__TTable: String, _private_effectSession__SQLiteEffectSession_TEffectHKT: String, _TRunResult_: String, _private_effectDialect__SQLiteDialect: String) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns SQLiteEffectDeleteWithout<this, TDynamic, "where">).
    pub fn where(_where: SQL) {
        // where(where: SQL | undefined): SQLiteEffectDeleteWithout<this, TDynamic, "where"> {
        //     this.config.where = where
        //     return this as any
    }
    // Original TypeScript signature (returns SQLiteEffectDeleteWithout<this, TDynamic, "limit">).
    pub fn limit(_limit: String /* number | Placeholder */) {
        // limit(limit: number | Placeholder): SQLiteEffectDeleteWithout<this, TDynamic, "limit"> {
        //     this.config.limit = limit
        //     return this as any
    }
    // Original TypeScript signature (returns SQLiteEffectDeleteReturningAll<this, TDynamic>
      returning<TSelectedFields extends SelectedFieldsFlat>(
        fields: TSelectedFields,
      ): SQLiteEffectDeleteReturning<this, TDynamic, TSelectedFields>
      returning(
        fields: SelectedFieldsFlat = getTableColumnsRuntime(this.table),
      ): SQLiteEffectDeleteReturning<this, TDynamic, any> | SQLiteEffectDeleteReturningAll<this, TDynamic>).
    pub fn returning() {
        // returning(): SQLiteEffectDeleteReturningAll<this, TDynamic>
        //   returning<TSelectedFields extends SelectedFieldsFlat>(
        //     fields: TSelectedFields,
        //   ): SQLiteEffectDeleteReturning<this, TDynamic, TSelectedFields>
        //   returning(
        //     fields: SelectedFieldsFlat = getTableColumnsRuntime(this.table),
        //   ): SQLiteEffectDeleteReturning<this, TDynamic, any> | SQLiteEffectDeleteReturningAll<this, TDynamic> {
        //     this.config.returning = orderSelectedFields<SQLiteColumn>(fields)
        //     return this as any
    }
    // Original TypeScript signature (returns SQL).
    pub fn getSQL() {
        // getSQL(): SQL {
        //     return this.effectDialect.buildDeleteQuery(this.config)
    }
    // Original TypeScript signature (returns Query).
    pub fn toSQL() {
        // toSQL(): Query {
        //     return this.effectDialect.sqlToQuery(this.getSQL())
    }
    // Original TypeScript signature (returns SQLiteEffectDeletePrepare<this, TEffectHKT>).
    pub fn _prepare() {
        // _prepare(): SQLiteEffectDeletePrepare<this, TEffectHKT> {
        //     return this.effectSession.prepareQuery(
        //       this.effectDialect.sqlToQuery(this.getSQL()),
        //       this.config.returning,
        //       this.config.returning ? "all" : "run",
        //     ) as SQLiteEffectDeletePrepare<this, TEffectHKT>
    }
    // Original TypeScript signature (returns SQLiteEffectDeletePrepare<this, TEffectHKT>).
    pub fn prepare() {
        // prepare(): SQLiteEffectDeletePrepare<this, TEffectHKT> {
        //     return this._prepare()
    }
    // Original TypeScript signature (returns SQLiteEffectDeleteDynamic<this>).
    pub fn $dynamic() {
        // $dynamic(): SQLiteEffectDeleteDynamic<this> {
        //     return this as any
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/* oxlint-disable */




















applyEffectWrapper(SQLiteEffectDeleteBase)"#;
