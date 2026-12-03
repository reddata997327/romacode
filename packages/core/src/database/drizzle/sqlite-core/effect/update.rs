//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/drizzle/sqlite-core/effect/update.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type * as Effect from "effect/Effect"
//   import { applyEffectWrapper, type QueryEffectHKTBase } from "drizzle-orm/effect-core/query-effect"
//   import { entityKind, is } from "drizzle-orm/entity"
//   import type { SelectResultFields } from "drizzle-orm/query-builders/select.types"
//   import type { RunnableQuery } from "drizzle-orm/runnable-query"
//   import { SelectionProxyHandler } from "drizzle-orm/selection-proxy"
//   import type { Placeholder, Query, SQL, SQLWrapper } from "drizzle-orm/sql/sql"
//   import type { SQLiteDialect } from "drizzle-orm/sqlite-core/dialect"
//   import type { SelectedFields, SQLiteSelectJoinConfig } from "drizzle-orm/sqlite-core/query-builders/select.types"
//   import type { SQLiteUpdateConfig, SQLiteUpdateSetSource } from "drizzle-orm/sqlite-core/query-builders/update"
//   import type { PreparedQueryConfig } from "drizzle-orm/sqlite-core/session"
//   import { SQLiteTable } from "drizzle-orm/sqlite-core/table"
//   import { SQLiteViewBase } from "drizzle-orm/sqlite-core/view-base"
//   import { Subquery } from "drizzle-orm/subquery"
//   import { type DrizzleTypeError, type UpdateSet, type ValueOrArray } from "drizzle-orm/utils"
//   import type { SQLiteColumn } from "drizzle-orm/sqlite-core/columns/common"
//   import {
//   import type { SQLiteEffectPreparedQuery, SQLiteEffectSession } from "./session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SQLiteEffectUpdateWithout = String /* TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectUpdateBase<
        T["_"]["table"],
        T["_"]["runResult"],
        T["_"]["from"],
        T["_"]["returning"],
        TDynamic,
        T["_"]["excludedMethods"] | K,
        T["_"]["effectHKT"]
      >,
      T["_"]["excludedMethods"] | K
    > */; // original: type SQLiteEffectUpdateWithout = TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectUpdateBase<
        T["_"]["table"],
        T["_"]["runResult"],
        T["_"]["from"],
        T["_"]["returning"],
        TDynamic,
        T["_"]["excludedMethods"] | K,
        T["_"]["effectHKT"]
      >,
      T["_"]["excludedMethods"] | K
    >
pub type SQLiteEffectUpdateWithJoins = String /* TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectUpdateBase<
        T["_"]["table"],
        T["_"]["runResult"],
        TFrom,
        T["_"]["returning"],
        TDynamic,
        Exclude<T["_"]["excludedMethods"] | "from", "leftJoin" | "rightJoin" | "innerJoin" | "fullJoin">,
        T["_"]["effectHKT"]
      >,
      Exclude<T["_"]["excludedMethods"] | "from", "leftJoin" | "rightJoin" | "innerJoin" | "fullJoin">
    > */; // original: type SQLiteEffectUpdateWithJoins = TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectUpdateBase<
        T["_"]["table"],
        T["_"]["runResult"],
        TFrom,
        T["_"]["returning"],
        TDynamic,
        Exclude<T["_"]["excludedMethods"] | "from", "leftJoin" | "rightJoin" | "innerJoin" | "fullJoin">,
        T["_"]["effectHKT"]
      >,
      Exclude<T["_"]["excludedMethods"] | "from", "leftJoin" | "rightJoin" | "innerJoin" | "fullJoin">
    >
pub type SQLiteEffectUpdateReturningAll = String /* SQLiteEffectUpdateWithout<
  SQLiteEffectUpdateBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["from"],
    T["_"]["table"]["$inferSelect"],
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
> */; // original: type SQLiteEffectUpdateReturningAll = SQLiteEffectUpdateWithout<
  SQLiteEffectUpdateBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["from"],
    T["_"]["table"]["$inferSelect"],
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
>
pub type SQLiteEffectUpdateReturning = String /* SQLiteEffectUpdateWithout<
  SQLiteEffectUpdateBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["from"],
    SelectResultFields<TSelectedFields>,
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
> */; // original: type SQLiteEffectUpdateReturning = SQLiteEffectUpdateWithout<
  SQLiteEffectUpdateBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["from"],
    SelectResultFields<TSelectedFields>,
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
>
pub type SQLiteEffectUpdateExecute = Vec<String /* T["_"]["returning"] extends undefined
  ? T["_"]["runResult"]
  : T["_"]["returning"] */>; // original: type SQLiteEffectUpdateExecute = T["_"]["returning"] extends undefined
  ? T["_"]["runResult"]
  : T["_"]["returning"][]
pub type SQLiteEffectUpdatePrepare = String /* T["_"]["effectHKT"],
> = SQLiteEffectPreparedQuery<
  PreparedQueryConfig & {
    run: T["_"]["runResult"]
    all: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".all() cannot be used without .returning()">
      : T["_"]["returning"][]
    get: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".get() cannot be used without .returning()">
      : T["_"]["returning"]
    values: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".values() cannot be used without .returning()">
      : any[][]
    execute: SQLiteEffectUpdateExecute<T>
  },
  TEffectHKT
> */; // original: type SQLiteEffectUpdatePrepare = T["_"]["effectHKT"],
> = SQLiteEffectPreparedQuery<
  PreparedQueryConfig & {
    run: T["_"]["runResult"]
    all: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".all() cannot be used without .returning()">
      : T["_"]["returning"][]
    get: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".get() cannot be used without .returning()">
      : T["_"]["returning"]
    values: T["_"]["returning"] extends undefined
      ? DrizzleTypeError<".values() cannot be used without .returning()">
      : any[][]
    execute: SQLiteEffectUpdateExecute<T>
  },
  TEffectHKT
>
pub type SQLiteEffectUpdateDynamic = String /* SQLiteEffectUpdate<
  T["_"]["table"],
  T["_"]["runResult"],
  T["_"]["from"],
  T["_"]["returning"],
  T["_"]["effectHKT"]
> */; // original: type SQLiteEffectUpdateDynamic = SQLiteEffectUpdate<
  T["_"]["table"],
  T["_"]["runResult"],
  T["_"]["from"],
  T["_"]["returning"],
  T["_"]["effectHKT"]
>
pub type SQLiteEffectUpdate = String /* SQLiteTable,
  TRunResult = unknown,
  TFrom extends SQLiteTable | Subquery | SQLiteViewBase | SQL | undefined = undefined,
  TReturning extends Record<string, unknown> | undefined = Record<string, unknown> | undefined,
  TEffectHKT extends QueryEffectHKTBase = QueryEffectHKTBase,
> = SQLiteEffectUpdateBase<TTable, TRunResult, TFrom, TReturning, true, never, TEffectHKT> */; // original: type SQLiteEffectUpdate = SQLiteTable,
  TRunResult = unknown,
  TFrom extends SQLiteTable | Subquery | SQLiteViewBase | SQL | undefined = undefined,
  TReturning extends Record<string, unknown> | undefined = Record<string, unknown> | undefined,
  TEffectHKT extends QueryEffectHKTBase = QueryEffectHKTBase,
> = SQLiteEffectUpdateBase<TTable, TRunResult, TFrom, TReturning, true, never, TEffectHKT>
pub type AnySQLiteEffectUpdate = String /* SQLiteEffectUpdateBase<any, any, any, any, any, any, any> */; // original: type AnySQLiteEffectUpdate = SQLiteEffectUpdateBase<any, any, any, any, any, any, any>
pub type SQLiteEffectUpdateJoinFn = String /* <
  TJoinedTable extends SQLiteTable | Subquery | SQLiteViewBase | SQL,
>(
  table: TJoinedTable,
  on:
    | ((
        updateTable: T["_"]["table"]["_"]["columns"],
        from: T["_"]["from"] extends SQLiteTable
          ? T["_"]["from"]["_"]["columns"]
          : T["_"]["from"] extends Subquery | SQLiteViewBase
            ? T["_"]["from"]["_"]["selectedFields"]
            : never,
      ) => SQL | undefined)
    | SQL
    | undefined,
) => T */; // original: type SQLiteEffectUpdateJoinFn = <
  TJoinedTable extends SQLiteTable | Subquery | SQLiteViewBase | SQL,
>(
  table: TJoinedTable,
  on:
    | ((
        updateTable: T["_"]["table"]["_"]["columns"],
        from: T["_"]["from"] extends SQLiteTable
          ? T["_"]["from"]["_"]["columns"]
          : T["_"]["from"] extends Subquery | SQLiteViewBase
            ? T["_"]["from"]["_"]["selectedFields"]
            : never,
      ) => SQL | undefined)
    | SQL
    | undefined,
) => T
#[derive(Debug, Clone, Default)]
pub struct SQLiteEffectUpdateBuilder {
}

impl SQLiteEffectUpdateBuilder {
    pub fn new(_protected_table__TTable: String, _protected_session__SQLiteEffectSession_TEffectHKT: String, _TRunResult_: String, _protected_dialect__SQLiteDialect: String) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns SQLiteEffectUpdateWithout<
        SQLiteEffectUpdateBase<TTable, TRunResult, undefined, undefined, false, never, TEffectHKT>,
        false,
        "leftJoin" | "rightJoin" | "innerJoin" | "fullJoin"
      >).
    pub fn set(_values: String /* SQLiteUpdateSetSource<TTable> */) {
        // set(
        //     values: SQLiteUpdateSetSource<TTable>,
        //   ): SQLiteEffectUpdateWithout<
        //     SQLiteEffectUpdateBase<TTable, TRunResult, undefined, undefined, false, never, TEffectHKT>,
        //     false,
        //     "leftJoin" | "rightJoin" | "innerJoin" | "fullJoin"
        //   > {
        //     return new SQLiteEffectUpdateBase(this.table, mapUpdateSet(this.table, values), this.session, this.dialect) as any
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SQLiteEffectUpdateBase {
    pub _: String /* { */,
    pub dialect: String /* "sqlite" */,
    pub table: TTable,
    pub resultType: String /* "async" */,
    pub runResult: TRunResult,
    pub from: TFrom,
    pub returning: TReturning,
    pub dynamic: TDynamic,
    pub excludedMethods: String /* _TExcludedMethods */,
    pub result: Vec<String /* TReturning extends undefined ? TRunResult : TReturning */>,
    pub effectHKT: TEffectHKT,
}
#[derive(Debug, Clone, Default)]
pub struct SQLiteEffectUpdateBase {
}

impl SQLiteEffectUpdateBase {
    pub fn new(_table: TTable, _set: UpdateSet, _private_effectSession__SQLiteEffectSession_TEffectHKT: String, _TRunResult_: String, _private_effectDialect__SQLiteDialect: String) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns is(table, Subquery)
                  ? table._.selectedFields
                  : is(table, SQLiteViewBase)
                    ? getViewSelectedFieldsRuntime(table).selectedFields
                    : undefined
              : undefined
            on = on(
              new Proxy(
                getTableColumnsRuntime(this.config.table),
                new SelectionProxyHandler().
    pub fn getTableColumnsRuntime(_table: String) {
        // getTableColumnsRuntime(table)
        //             : is(table, Subquery)
        //               ? table._.selectedFields
        //               : is(table, SQLiteViewBase)
        //                 ? getViewSelectedFieldsRuntime(table).selectedFields
        //                 : undefined
        //           : undefined
        //         on = on(
        //           new Proxy(
        //             getTableColumnsRuntime(this.config.table),
        //             new SelectionProxyHandler({ sqlAliasedBehavior: "sql", sqlBehavior: "sql"
    }
    // Original TypeScript signature (returns SQLiteEffectUpdateWithout<this, TDynamic, "where">).
    pub fn where(_where: SQL) {
        // where(where: SQL | undefined): SQLiteEffectUpdateWithout<this, TDynamic, "where"> {
        //     this.config.where = where
        //     return this as any
    }
    // Original TypeScript signature (returns SQLiteEffectUpdateWithout<this, TDynamic, "limit">).
    pub fn limit(_limit: String /* number | Placeholder */) {
        // limit(limit: number | Placeholder): SQLiteEffectUpdateWithout<this, TDynamic, "limit"> {
        //     this.config.limit = limit
        //     return this as any
    }
    // Original TypeScript signature (returns SQLiteEffectUpdateReturningAll<this, TDynamic>
      returning<TSelectedFields extends SelectedFields>(
        fields: TSelectedFields,
      ): SQLiteEffectUpdateReturning<this, TDynamic, TSelectedFields>
      returning(
        fields: SelectedFields = getTableColumnsRuntime(this.config.table),
      ): SQLiteEffectUpdateWithout<AnySQLiteEffectUpdate, TDynamic, "returning">).
    pub fn returning() {
        // returning(): SQLiteEffectUpdateReturningAll<this, TDynamic>
        //   returning<TSelectedFields extends SelectedFields>(
        //     fields: TSelectedFields,
        //   ): SQLiteEffectUpdateReturning<this, TDynamic, TSelectedFields>
        //   returning(
        //     fields: SelectedFields = getTableColumnsRuntime(this.config.table),
        //   ): SQLiteEffectUpdateWithout<AnySQLiteEffectUpdate, TDynamic, "returning"> {
        //     this.config.returning = orderSelectedFields<SQLiteColumn>(fields)
        //     return this as any
    }
    // Original TypeScript signature (returns SQL).
    pub fn getSQL() {
        // getSQL(): SQL {
        //     return this.effectDialect.buildUpdateQuery(this.config)
    }
    // Original TypeScript signature (returns Query).
    pub fn toSQL() {
        // toSQL(): Query {
        //     return this.effectDialect.sqlToQuery(this.getSQL())
    }
    // Original TypeScript signature (returns SQLiteEffectUpdatePrepare<this, TEffectHKT>).
    pub fn _prepare() {
        // _prepare(): SQLiteEffectUpdatePrepare<this, TEffectHKT> {
        //     return this.effectSession.prepareQuery(
        //       this.effectDialect.sqlToQuery(this.getSQL()),
        //       this.config.returning,
        //       this.config.returning ? "all" : "run",
        //     ) as SQLiteEffectUpdatePrepare<this, TEffectHKT>
    }
    // Original TypeScript signature (returns SQLiteEffectUpdatePrepare<this, TEffectHKT>).
    pub fn prepare() {
        // prepare(): SQLiteEffectUpdatePrepare<this, TEffectHKT> {
        //     return this._prepare()
    }
    // Original TypeScript signature (returns SQLiteEffectUpdateDynamic<this>).
    pub fn $dynamic() {
        // $dynamic(): SQLiteEffectUpdateDynamic<this> {
        //     return this as any
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/* oxlint-disable */
























applyEffectWrapper(SQLiteEffectUpdateBase)"#;
