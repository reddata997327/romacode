//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/recorded-runner.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { HttpRecorder } from "@romacode/http-recorder"
//   import { test, type TestOptions } from "bun:test"
//   import { Effect, type Layer } from "effect"
//   import { testEffect } from "./lib/effect.js"
//   import { cassetteName, classifiedTags, matchesSelected, missingEnv, unique } from "./recorded-utils.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RecordedBody = String /* Effect.Effect<A, E, R> | (() => Effect.Effect<A, E, R>) */; // original: type RecordedBody = Effect.Effect<A, E, R> | (() => Effect.Effect<A, E, R>)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordedGroupOptions {
    pub prefix: String,
    pub provider: Option<String>,
    pub protocol: Option<String>,
    pub requires: Option<String /* ReadonlyArray<string> */>,
    pub tags: Option<String /* ReadonlyArray<string> */>,
    pub metadata: Option<String /* HttpRecorder.CassetteMetadata */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordedCaseOptions {
    pub cassette: Option<String>,
    pub id: Option<String>,
    pub provider: Option<String>,
    pub protocol: Option<String>,
    pub requires: Option<String /* ReadonlyArray<string> */>,
    pub tags: Option<String /* ReadonlyArray<string> */>,
    pub metadata: Option<String /* HttpRecorder.CassetteMetadata */>,
}
pub const recordedEffectGroup_SOURCE: &str = r#"<
  R,
  E,
  Options extends RecordedGroupOptions,
  CaseOptions extends RecordedCaseOptions,
>(input: {
  readonly duplicateLabel: string
  readonly options: Options
  readonly cassetteExists: (cassette: string) => boolean
  readonly layer: (input: {
    readonly cassette: string
    readonly tags: ReadonlyArray<string>
    readonly metadata: HttpRecorder.CassetteMetadata
    readonly recording: boolean
    readonly options: Options
    readonly caseOptions: CaseOptions
  }) => Layer.Layer<R, E>
}) => {
  const cassettes = new Set<string>()

  const run = <A, E2>(
    name: string,
    caseOptions: CaseOptions,
    body: RecordedBody<A, E2, R>,
    testOptions?: number | TestOptions,
  ) => {
    const cassette = cassetteName(input.options.prefix, name, caseOptions)
    if (cassettes.has(cassette)) throw new Error(`Duplicate ${input.duplicateLabel} "${cassette}"`)
    cassettes.add(cassette)
    const tags = unique([
      ...classifiedTags(input.options),
      ...classifiedTags({
        provider: caseOptions.provider,
        protocol: caseOptions.protocol,
        tags: caseOptions.tags,
      }),
    ])

    if (!matchesSelected({ prefix: input.options.prefix, name, cassette, tags }))
      return test.skip(name, () => {}, testOptions)

    const recording = process.env.RECORD === "true"
    if (recording) {
      if (missingEnv([...(input.options.requires ?? []), ...(caseOptions.requires ?? [])]).length > 0) {
        return test.skip(name, () => {}, testOptions)
     ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
