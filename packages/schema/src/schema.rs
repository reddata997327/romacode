//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/schema.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DateTime, Option, Schema, SchemaGetter } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PositiveInt_SOURCE: &str = r#"Schema.Int.check(Schema.isGreaterThan(0))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const NonNegativeInt_SOURCE: &str = r#"Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RelativePath_SOURCE: &str = r#"Schema.String.pipe(
  Schema.brand("RelativePath"),
  Schema.annotate({ identifier: "RelativePath" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RelativePath = String /* typeof RelativePath.Type */; // original: type RelativePath = typeof RelativePath.Type
pub const AbsolutePath_SOURCE: &str = r#"Schema.String.pipe(
  Schema.brand("AbsolutePath"),
  Schema.annotate({ identifier: "AbsolutePath" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AbsolutePath = String /* typeof AbsolutePath.Type */; // original: type AbsolutePath = typeof AbsolutePath.Type
pub const optional_SOURCE: &str = r#"<S extends Schema.Top>(schema: S) =>
  Schema.optionalKey(schema).pipe(
    Schema.decodeTo(Schema.optional(Schema.toType(schema)), {
      decode: SchemaGetter.passthrough({ strict: false }),
      encode: SchemaGetter.transformOptional(Option.filter((value) => value !== undefined)),
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withStatics_SOURCE: &str = r#"<S extends object, M extends Record<string, unknown>>(schema: S, methods: M): S & M =>
  Object.defineProperties(schema, Object.getOwnPropertyDescriptors(methods)) as S & M"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const statics_SOURCE: &str = r#"<S extends object, M extends Record<string, unknown>>(methods: (schema: S) => M) =>
  (schema: S): S & M =>
    withStatics(schema, methods(schema))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DateTimeUtcFromMillis_SOURCE: &str = r#"Schema.Finite.pipe(
  Schema.decodeTo(Schema.DateTimeUtc, {
    decode: SchemaGetter.transform((value) => DateTime.makeUnsafe(value)),
    encode: SchemaGetter.transform((value) => DateTime.toEpochMillis(value)),
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Effect schemas expose `make` through prototype getters, so `Object.assign` cannot override it.
// Defining the properties replaces a constructor as long as the schema's own `make` has not been read."#;
