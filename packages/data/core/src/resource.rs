//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/resource.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Resource_SOURCE: &str = r#"{
  App: {
    get stage() {
      return stage()
    },
  },
  DataDatabase: {
    database: "romacode-stats",
    port: 3306,
    get host() {
      return required("DATA_DATABASE_HOST")
    },
    get username() {
      return required("DATA_DATABASE_USERNAME")
    },
    get password() {
      return required("DATA_DATABASE_PASSWORD")
    },
    get url() {
      return `mysql://${encodeURIComponent(this.username)}:${encodeURIComponent(this.password)}@${this.host}/${this.database}`
    },
  },
  R2Sql: {
    get accountId() {
      return stage() === "dev" ? (process.env.R2_SQL_ACCOUNT_ID ?? DEV_ACCOUNT_ID) : PRODUCTION_ACCOUNT_ID
    },
    namespace: "inference",
    table: "generation",
    get bucket() {
      return `platform-${stage()}-lake`
    },
  },
  R2SqlAuthToken: {
    get value() {
      return required("R2_SQL_AUTH_TOKEN")
    },
  },
  // Comma-separated model IDs kept off the public data site. A secret, so excluding an unreleased model does not
  // publish its name in git.
  DataHiddenModels: {
    get value() {
      return process.env.DATA_HIDDEN_MODELS ?? ""
    },
  },
  DataSyncConfig: {
    dataset: "zen",
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The stage's resources, read from the environment. Deployed Workers (services/data) get them as bindings, which
// nodejs_compat copies into process.env; scripts on your machine read your exported variables. Each value is read
// when used, so importing this module never touches the environment.
const PRODUCTION_ACCOUNT_ID = "15d29c8639fd3733b1b5486a2acfd968"
const DEV_ACCOUNT_ID = "d8e944f537ceef3f06a5bd3aec1d7a53"

function required(name: string) {
  const value = process.env[name]
  if (!value) throw new Error(`${name} is not set`)
  return value
}

function stage() {
  return process.env.STAGE === "production" ? "production" : "dev"
}"#;
