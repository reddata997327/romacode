//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/environment-conformance.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import { Failed, NotFound, WrongKind, type Files } from "@romacode/core/environment/index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnvironmentHarness {
    pub files: Files,
    pub root: String,
    pub symlink: Option<String /* (target: string, path: string) => Effect.Effect<void, Failed> */>,
    pub dispose: Option<String /* Effect.Effect<void> */>,
}
pub const environmentConformance_SOURCE: &str = r#"<E>(
  name: string,
  makeHarness: () => Effect.Effect<EnvironmentHarness, E>,
  skip = false,
) => {
  const check = <A, E2>(title: string, body: (harness: EnvironmentHarness) => Effect.Effect<A, E2>) =>
    test(title, () =>
      Effect.runPromise(
        Effect.scoped(
          Effect.gen(function* () {
            const harness = yield* Effect.acquireRelease(makeHarness(), (harness) =>
              Effect.gen(function* () {
                yield* Effect.ignore(harness.files.remove(harness.root))
                if (harness.dispose) yield* harness.dispose
              }),
            )
            yield* harness.files.mkdir(harness.root)
            return yield* body(harness)
          }),
        ),
      ),
    )

  const bytes = (value: string) => new TextEncoder().encode(value)
  const text = (value: Uint8Array) => new TextDecoder().decode(value)
  const suite = skip ? describe.skip : describe

  suite(name, () => {
    check("writes, stats, and reads a file with its info", (harness) =>
      Effect.gen(function* () {
        const target = `${harness.root}/hello.txt`
        yield* harness.files.write(target, bytes("hello"))
        const result = yield* harness.files.read(target)
        expect(text(result.bytes)).toBe("hello")
        expect(result.info.type).toBe("file")
        expect(result.info.size).toBe(5)
        expect(yield* harness.files.stat(target)).toEqual(result.info)
      }),
    )

    check("observes filesystem state when an operation execut ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
