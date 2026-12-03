//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/decision-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import type {
//   import type { RequestExecutor } from "./route/executor.js"
//   import { AIError, InvalidProviderOutputError } from "./schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Execute = String /* RequestExecutor.Interface["execute"] */; // original: type Execute = RequestExecutor.Interface["execute"]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub generate: String /* <Options extends DecisionOptions, const Questions extends DecisionQuestions>( */,
    pub request: String /* DecisionRequest<DecisionModel<Options>, Questions>, */,
}
pub const make_SOURCE: &str = r#"(execute: Execute): Interface => ({
  generate: Effect.fnUntraced(function* (request) {
    const route = request.model.route
    const response = yield* route.generate(request, execute)
    if (answersMatch(request.questions, response.answers))
      return response as DecisionResponseFor<typeof request.questions>
    return yield* new AIError({
      reason: new InvalidProviderOutputError({
        route: route.id,
        message: "Decision answers do not match the requested questions",
        cause: response.answers,
      }),
    })
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Host bugs (a missing or extra answer, an option that wasn't offered, a score off the scale) fail the whole call. */
const answersMatch = (questions: ReadonlyArray<DecisionQuestion>, answers: ReadonlyArray<DecisionAnswer>) =>
  questions.length === answers.length &&
  questions.every((question, index) => {
    const answer = answers[index]
    if (answer.name !== question.name) return false
    if (answer.type === "error") return true
    if (question.type === "predicate") return answer.type === "predicate"
    if (question.type === "choice") {
      if (answer.type !== "choice") return false
      const values = question.choices.map((choice) => choice.value)
      return (
        values.includes(answer.choice) &&
        sameMembers(
          values,
          answer.probabilities.map((item) => item.value),
        )
      )
    }
    if (answer.type !== "score" || answer.score < 0 || answer.score > question.levels.length - 1) return false
    return sameMembers(
      question.levels.map((_, level) => level),
      answer.probabilities.map((item) => item.value),
    )
  })

const sameMembers = <A>(expected: ReadonlyArray<A>, received: ReadonlyArray<A>) =>
  expected.length === received.length &&
  new Set(received).size === received.length &&
  received.every((item) => expected.includes(item))"#;
