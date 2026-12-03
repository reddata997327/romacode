//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/drizzle/sqlite-core/effect/insert.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type * as Effect from "effect/Effect"
//   import { applyEffectWrapper, type QueryEffectHKTBase } from "drizzle-orm/effect-core/query-effect"
//   import { entityKind, is } from "drizzle-orm/entity"
//   import type { SelectResultFields } from "drizzle-orm/query-builders/select.types"
//   import type { TypedQueryBuilder } from "drizzle-orm/query-builders/query-builder"
//   import type { RunnableQuery } from "drizzle-orm/runnable-query"
//   import type { Query, SQLWrapper } from "drizzle-orm/sql/sql"
//   import { SQL, sql } from "drizzle-orm/sql/sql"
//   import type { SQLiteDialect } from "drizzle-orm/sqlite-core/dialect"
//   import type { IndexColumn } from "drizzle-orm/sqlite-core/indexes"
//   import type {
//   import type { SelectedFieldsFlat } from "drizzle-orm/sqlite-core/query-builders/select.types"
//   import type { PreparedQueryConfig } from "drizzle-orm/sqlite-core/session"
//   import { SQLiteTable } from "drizzle-orm/sqlite-core/table"
//   import { type DrizzleTypeError, haveSameKeys } from "drizzle-orm/utils"
//   import type { SQLiteColumn } from "drizzle-orm/sqlite-core/columns/common"
//   import { QueryBuilder } from "drizzle-orm/sqlite-core/query-builders/query-builder"
//   import type { SQLiteUpdateSetSource } from "drizzle-orm/sqlite-core/query-builders/update"
//   import { getTableColumnsRuntime, mapUpdateSet, orderSelectedFields } from "../../internal/drizzle-utils.js"
//   import type { SQLiteEffectPreparedQuery, SQLiteEffectSession } from "./session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SQLiteEffectInsertWithout = String /* TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectInsertBase<
        T["_"]["table"],
        T["_"]["runResult"],
        T["_"]["returning"],
        TDynamic,
        T["_"]["excludedMethods"] | K,
        T["_"]["effectHKT"]
      >,
      T["_"]["excludedMethods"] | K
    > */; // original: type SQLiteEffectInsertWithout = TDynamic extends true
  ? T
  : Omit<
      SQLiteEffectInsertBase<
        T["_"]["table"],
        T["_"]["runResult"],
        T["_"]["returning"],
        TDynamic,
        T["_"]["excludedMethods"] | K,
        T["_"]["effectHKT"]
      >,
      T["_"]["excludedMethods"] | K
    >
pub type SQLiteEffectInsertReturning = String /* SQLiteEffectInsertWithout<
  SQLiteEffectInsertBase<
    T["_"]["table"],
    T["_"]["runResult"],
    SelectResultFields<TSelectedFields>,
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
> */; // original: type SQLiteEffectInsertReturning = SQLiteEffectInsertWithout<
  SQLiteEffectInsertBase<
    T["_"]["table"],
    T["_"]["runResult"],
    SelectResultFields<TSelectedFields>,
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
>
pub type SQLiteEffectInsertReturningAll = String /* SQLiteEffectInsertWithout<
  SQLiteEffectInsertBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["table"]["$inferSelect"],
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
> */; // original: type SQLiteEffectInsertReturningAll = SQLiteEffectInsertWithout<
  SQLiteEffectInsertBase<
    T["_"]["table"],
    T["_"]["runResult"],
    T["_"]["table"]["$inferSelect"],
    TDynamic,
    T["_"]["excludedMethods"],
    T["_"]["effectHKT"]
  >,
  TDynamic,
  "returning"
>
pub type SQLiteEffectInsertDynamic = String /* SQLiteEffectInsert<
  T["_"]["table"],
  T["_"]["runResult"],
  T["_"]["returning"],
  T["_"]["effectHKT"]
> */; // original: type SQLiteEffectInsertDynamic = SQLiteEffectInsert<
  T["_"]["table"],
  T["_"]["runResult"],
  T["_"]["returning"],
  T["_"]["effectHKT"]
>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SQLiteEffectInsertOnConflictDoUpdateConfig {
    pub target: Vec<String /* IndexColumn | IndexColumn */>,
    pub where: Option<SQL>,
    pub targetWhere: Option<SQL>,
    pub setWhere: Option<SQL>,
    pub set: String /* SQLiteUpdateSetSource<T["_"]["table"]> */,
}
pub type SQLiteEffectInsertExecute = Vec<String /* T["_"]["returning"] extends undefined
  ? T["_"]["runResult"]
  : T["_"]["returning"] */>; // original: type SQLiteEffectInsertExecute = T["_"]["returning"] extends undefined
  ? T["_"]["runResult"]
  : T["_"]["returning"][]
pub type SQLiteEffectInsertPrepare = String /* T["_"]["effectHKT"],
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
    execute: SQLiteEffectInsertExecute<T>
  },
  TEffectHKT
> */; // original: type SQLiteEffectInsertPrepare = T["_"]["effectHKT"],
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
    execute: SQLiteEffectInsertExecute<T>
  },
  TEffectHKT
>
pub type SQLiteEffectInsert = String /* SQLiteTable,
  TRunResult = unknown,
  TReturning = any,
  TEffectHKT extends QueryEffectHKTBase = QueryEffectHKTBase,
> = SQLiteEffectInsertBase<TTable, TRunResult, TReturning, true, never, TEffectHKT> */; // original: type SQLiteEffectInsert = SQLiteTable,
  TRunResult = unknown,
  TReturning = any,
  TEffectHKT extends QueryEffectHKTBase = QueryEffectHKTBase,
> = SQLiteEffectInsertBase<TTable, TRunResult, TReturning, true, never, TEffectHKT>
pub type AnySQLiteEffectInsert = String /* SQLiteEffectInsertBase<any, any, any, any, any, any> */; // original: type AnySQLiteEffectInsert = SQLiteEffectInsertBase<any, any, any, any, any, any>
#[derive(Debug, Clone, Default)]
pub struct SQLiteEffectInsertBuilder {
}

impl SQLiteEffectInsertBuilder {
    pub fn new(_protected_table__TTable: String, _protected_session__SQLiteEffectSession_TEffectHKT: String, _TRunResult_: String, _protected_dialect__SQLiteDialect: String) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
      values(
        values: SQLiteInsertValue<TTable>[],
      ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
      values(
        values: SQLiteInsertValue<TTable> | SQLiteInsertValue<TTable>[],
      ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>).
    pub fn values(_value: String /* SQLiteInsertValue<TTable> */) {
        // values(
        //     value: SQLiteInsertValue<TTable>,
        //   ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
        //   values(
        //     values: SQLiteInsertValue<TTable>[],
        //   ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
        //   values(
        //     values: SQLiteInsertValue<TTable> | SQLiteInsertValue<TTable>[],
        //   ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT> {
        //     values = Array.isArray(values) ? values : [values]
        //     if (values.length === 0) {
        //       throw new Error("values() must be called with at least one value")
        //     }
        //     return new SQLiteEffectInsertBase(this.table, values, this.session, this.dialect)
    }
    // Original TypeScript signature (returns SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
      select(
        selectQuery: TypedQueryBuilder<SQLiteInsertSelection<TTable>>,
      ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
      select(
        selectQuery:
          | SQL
          | TypedQueryBuilder<SQLiteInsertSelection<TTable>>
          | ((qb: QueryBuilder) => TypedQueryBuilder<SQLiteInsertSelection<TTable>> | SQL),
      ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>).
    pub fn select(_selectQuery: SQL) {
        // select(selectQuery: SQL): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
        //   select(
        //     selectQuery: TypedQueryBuilder<SQLiteInsertSelection<TTable>>,
        //   ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT>
        //   select(
        //     selectQuery:
        //       | SQL
        //       | TypedQueryBuilder<SQLiteInsertSelection<TTable>>
        //       | ((qb: QueryBuilder) => TypedQueryBuilder<SQLiteInsertSelection<TTable>> | SQL),
        //   ): SQLiteEffectInsertBase<TTable, TRunResult, undefined, false, never, TEffectHKT> {
        //     const select = typeof selectQuery === "function" ? selectQuery(new QueryBuilder()) : selectQuery
        //
        //     if (!is(select, SQL) && !haveSameKeys(getTableColumnsRuntime(this.table), select._.selectedFields)) {
        //       throw new Error(
        //         "Insert select error: selected fields are not the same or are in a different order compared to the table definition",
        //       )
        //     }
        //
        //     return new SQLiteEffectInsertBase(this.table, select, this.session, this.dialect, true)
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SQLiteEffectInsertBase {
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
pub struct SQLiteEffectInsertBase {
}

impl SQLiteEffectInsertBase {
    pub fn new(_table: TTable, _values: String /* SQLiteInsertConfig["values"] */, _private_effectSession__SQLiteEffectSession_TEffectHKT: String, _TRunResult_: String, _private_effectDialect__SQLiteDialect: String, _select: bool) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns SQLiteEffectInsertReturningAll<this, TDynamic>
      returning<TSelectedFields extends SelectedFieldsFlat>(
        fields: TSelectedFields,
      ): SQLiteEffectInsertReturning<this, TDynamic, TSelectedFields>
      returning(
        fields: SelectedFieldsFlat = getTableColumnsRuntime(this.config.table),
      ): SQLiteEffectInsertWithout<AnySQLiteEffectInsert, TDynamic, "returning">).
    pub fn returning() {
        // returning(): SQLiteEffectInsertReturningAll<this, TDynamic>
        //   returning<TSelectedFields extends SelectedFieldsFlat>(
        //     fields: TSelectedFields,
        //   ): SQLiteEffectInsertReturning<this, TDynamic, TSelectedFields>
        //   returning(
        //     fields: SelectedFieldsFlat = getTableColumnsRuntime(this.config.table),
        //   ): SQLiteEffectInsertWithout<AnySQLiteEffectInsert, TDynamic, "returning"> {
        //     this.config.returning = orderSelectedFields<SQLiteColumn>(fields)
        //     return this as any
    }
    // Original TypeScript signature (returns this).
    pub fn onConflictDoNothing(_config: String /* { target?: IndexColumn | IndexColumn[]; where?: SQL } = {} */) {
        // onConflictDoNothing(config: { target?: IndexColumn | IndexColumn[]; where?: SQL
    }
    // Original TypeScript signature (returns this).
    pub fn onConflictDoUpdate(_config: String /* SQLiteEffectInsertOnConflictDoUpdateConfig<this> */) {
        // onConflictDoUpdate(config: SQLiteEffectInsertOnConflictDoUpdateConfig<this>): this {
        //     if (config.where && (config.targetWhere || config.setWhere)) {
        //       throw new Error(
        //         'You cannot use both "where" and "targetWhere"/"setWhere" at the same time - "where" is deprecated, use "targetWhere" or "setWhere" instead.',
        //       )
        //     }
        //
        //     if (!this.config.onConflict) this.config.onConflict = []
        //
        //     const whereSql = config.where ? sql` where ${config.where}` : undefined
        //     const targetWhereSql = config.targetWhere ? sql` where ${config.targetWhere}` : undefined
        //     const setWhereSql = config.setWhere ? sql` where ${config.setWhere}` : undefined
        //     const targetSql = Array.isArray(config.target) ? sql`${config.target}` : sql`${[config.target]}`
        //     const setSql = this.effectDialect.buildUpdateSet(
        //       this.config.table,
        //       mapUpdateSet(this.config.table, config.set as SQLiteUpdateSetSource<TTable>),
        //     )
        //     this.config.onConflict.push(
        //       sql` on conflict ${targetSql}${targetWhereSql} do update set ${setSql}${whereSql}${setWhereSql}`,
        //     )
        //     return this
    }
    // Original TypeScript signature (returns SQL).
    pub fn getSQL() {
        // getSQL(): SQL {
        //     return this.effectDialect.buildInsertQuery(this.config)
    }
    // Original TypeScript signature (returns Query).
    pub fn toSQL() {
        // toSQL(): Query {
        //     return this.effectDialect.sqlToQuery(this.getSQL())
    }
    // Original TypeScript signature (returns SQLiteEffectInsertPrepare<this, TEffectHKT>).
    pub fn _prepare() {
        // _prepare(): SQLiteEffectInsertPrepare<this, TEffectHKT> {
        //     return this.effectSession.prepareQuery(
        //       this.effectDialect.sqlToQuery(this.getSQL()),
        //       this.config.returning,
        //       this.config.returning ? "all" : "run",
        //     ) as SQLiteEffectInsertPrepare<this, TEffectHKT>
    }
    // Original TypeScript signature (returns SQLiteEffectInsertPrepare<this, TEffectHKT>).
    pub fn prepare() {
        // prepare(): SQLiteEffectInsertPrepare<this, TEffectHKT> {
        //     return this._prepare()
    }
    // Original TypeScript signature (returns SQLiteEffectInsertDynamic<this>).
    pub fn $dynamic() {
        // $dynamic(): SQLiteEffectInsertDynamic<this> {
        //     return this as any
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/* oxlint-disable */


























applyEffectWrapper(SQLiteEffectInsertBase)"#;
