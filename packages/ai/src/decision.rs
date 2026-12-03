//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/decision.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { AI } from "./ai.js"
//   import type { Execute } from "./decision-client.js"
//   import { Media } from "./media.js"
//   import { tryRequest } from "./media-model.js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DecisionTextPart_SOURCE: &str = r#"Schema.Struct({ type: Schema.Literal("text"), text: Schema.String })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DecisionJsonPart_SOURCE: &str = r#"Schema.Struct({ type: Schema.Literal("json"), value: Schema.Json })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DecisionMediaPart_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("media"),
  media: Media.AssetSchema,
  filename: Schema.optional(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DecisionPart_SOURCE: &str = r#"Schema.Union([DecisionTextPart, DecisionJsonPart, DecisionMediaPart]).pipe(
  Schema.toTaggedUnion("type"),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DecisionPart = String /* Schema.Schema.Type<typeof DecisionPart> */; // original: type DecisionPart = Schema.Schema.Type<typeof DecisionPart>
pub type DecisionMediaPartInput = String /* Omit<typeof DecisionMediaPart.Type, "media"> & {
  readonly media: Media.Input
  readonly mediaType?: string
} */; // original: type DecisionMediaPartInput = Omit<typeof DecisionMediaPart.Type, "media"> & {
  readonly media: Media.Input
  readonly mediaType?: string
}
pub type DecisionPartInput = String /* Exclude<DecisionPart, { readonly type: "media" }> | DecisionMediaPartInput */; // original: type DecisionPartInput = Exclude<DecisionPart, { readonly type: "media" }> | DecisionMediaPartInput
pub type DecisionInput = String /* typeof Schema.JsonObject.Type | ReadonlyArray<DecisionPartInput> */; // original: type DecisionInput = typeof Schema.JsonObject.Type | ReadonlyArray<DecisionPartInput>
pub const ChoiceValue_SOURCE: &str = r#"Schema.Union([Schema.String, Schema.Boolean])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ChoiceValue = String /* Schema.Schema.Type<typeof ChoiceValue> */; // original: type ChoiceValue = Schema.Schema.Type<typeof ChoiceValue>
pub const PredicateQuestion_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("predicate"),
  instructions: Schema.String,
  /** What counts as true and as false, for statements the instructions alone leave ambiguous. */
  criteria: Schema.optional(
    Schema.Struct({ true: Schema.optional(Schema.String), false: Schema.optional(Schema.String) }),
  ),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PredicateQuestion = String /* Schema.Schema.Type<typeof PredicateQuestion> */; // original: type PredicateQuestion = Schema.Schema.Type<typeof PredicateQuestion>
pub const ChoiceQuestion_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("choice"),
  instructions: Schema.String,
  choices: Schema.Array(Schema.Struct({ value: ChoiceValue, description: Schema.optional(Schema.String) })),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ChoiceQuestion = String /* Schema.Schema.Type<typeof ChoiceQuestion> */; // original: type ChoiceQuestion = Schema.Schema.Type<typeof ChoiceQuestion>
pub const ScoreQuestion_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("score"),
  instructions: Schema.String,
  levels: Schema.Array(Schema.Struct({ label: Schema.String, description: Schema.optional(Schema.String) })),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ScoreQuestion = String /* Schema.Schema.Type<typeof ScoreQuestion> */; // original: type ScoreQuestion = Schema.Schema.Type<typeof ScoreQuestion>
pub const DecisionQuestion_SOURCE: &str = r#"Schema.Union([PredicateQuestion, ChoiceQuestion, ScoreQuestion]).pipe(
  Schema.toTaggedUnion("type"),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DecisionQuestion = String /* Schema.Schema.Type<typeof DecisionQuestion> */; // original: type DecisionQuestion = Schema.Schema.Type<typeof DecisionQuestion>
pub type DecisionQuestions = String /* ReadonlyArray<DecisionQuestion> */; // original: type DecisionQuestions = ReadonlyArray<DecisionQuestion>
pub const PredicateAnswer_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("predicate"),
  probability: Probability,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PredicateAnswer = String /* Schema.Schema.Type<typeof PredicateAnswer> */; // original: type PredicateAnswer = Schema.Schema.Type<typeof PredicateAnswer>
pub const ChoiceAnswer_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("choice"),
  choice: ChoiceValue,
  probabilities: Schema.Array(Schema.Struct({ value: ChoiceValue, probability: Probability })),
  confidence: Probability,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ChoiceAnswer = String /* Schema.Schema.Type<typeof ChoiceAnswer> */; // original: type ChoiceAnswer = Schema.Schema.Type<typeof ChoiceAnswer>
pub const ScoreAnswer_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("score"),
  score: Schema.Number,
  probabilities: Schema.Array(Schema.Struct({ value: Schema.Int, label: Schema.String, probability: Probability })),
  confidence: Probability,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ScoreAnswer = String /* Schema.Schema.Type<typeof ScoreAnswer> */; // original: type ScoreAnswer = Schema.Schema.Type<typeof ScoreAnswer>
pub type DecisionErrorReason = String /* OpenString<"refusal"> */; // original: type DecisionErrorReason = OpenString<"refusal">
pub const DecisionErrorReason_SOURCE: &str = r#"Schema.Union([Schema.Literal("refusal"), Schema.String])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DecisionErrorAnswer_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  type: Schema.Literal("error"),
  reason: DecisionErrorReason,
  message: Schema.optional(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DecisionErrorAnswer = String /* Schema.Schema.Type<typeof DecisionErrorAnswer> */; // original: type DecisionErrorAnswer = Schema.Schema.Type<typeof DecisionErrorAnswer>
pub const DecisionAnswer_SOURCE: &str = r#"Schema.Union([PredicateAnswer, ChoiceAnswer, ScoreAnswer, DecisionErrorAnswer]).pipe(
  Schema.toTaggedUnion("type"),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DecisionAnswer = String /* Schema.Schema.Type<typeof DecisionAnswer> */; // original: type DecisionAnswer = Schema.Schema.Type<typeof DecisionAnswer>
pub type DecisionAnswerFor = String /* | (Question extends { readonly type: "predicate" }
      ? PredicateAnswer & { readonly name: Question["name"] }
      : Question extends { readonly type: "choice" }
        ? {
            readonly name: Question["name"]
            readonly type: "choice"
            readonly choice: ChoiceValueOf<Question>
            readonly probabilities: ReadonlyArray<{
              readonly value: ChoiceValueOf<Question>
              readonly probability: number
            }>
            readonly confidence: number
          }
        : ScoreAnswer & { readonly name: Question["name"] })
  | (DecisionErrorAnswer & { readonly name: Question["name"] }) */; // original: type DecisionAnswerFor = | (Question extends { readonly type: "predicate" }
      ? PredicateAnswer & { readonly name: Question["name"] }
      : Question extends { readonly type: "choice" }
        ? {
            readonly name: Question["name"]
            readonly type: "choice"
            readonly choice: ChoiceValueOf<Question>
            readonly probabilities: ReadonlyArray<{
              readonly value: ChoiceValueOf<Question>
              readonly probability: number
            }>
            readonly confidence: number
          }
        : ScoreAnswer & { readonly name: Question["name"] })
  | (DecisionErrorAnswer & { readonly name: Question["name"] })
pub type DecisionAnswersFor = String; // original interface had only unsupported members
pub type DecisionOptions = String /* Record<string, unknown> */; // original: type DecisionOptions = Record<string, unknown>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecisionModelRoute {
    pub id: String,
}
#[derive(Debug, Clone, Default)]
pub struct DecisionModelCompatibility {
}

impl DecisionModelCompatibility {
}
#[derive(Debug, Clone, Default)]
pub struct DecisionModel {
}

impl DecisionModel {
    pub fn new(_input: String /* DecisionModel.Input<Options> */) -> Self {
        Default::default()
    }

}
pub const DecisionModelSchema_SOURCE: &str = r#"Schema.declare((value): value is DecisionModel => value instanceof DecisionModel, {
  expected: "Decision.Model",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DecisionModelOptions = String /* Model extends DecisionModel<infer Options> ? Options : never */; // original: type DecisionModelOptions = Model extends DecisionModel<infer Options> ? Options : never
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecisionRequest {
    pub input: String /* ReadonlyArray<DecisionPart> */,
    pub questions: Questions,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecisionRequestInput {
    pub input: DecisionInput,
    pub questions: Questions,
}
#[derive(Debug, Clone, Default)]
pub struct DecisionUsage {
}

impl DecisionUsage {
}
#[derive(Debug, Clone, Default)]
pub struct DecisionResponse {
}

impl DecisionResponse {
}
pub type DecisionResponseFor = String /* Omit<DecisionResponse, "answers"> & {
  readonly answers: DecisionAnswersFor<Questions>
} */; // original: type DecisionResponseFor = Omit<DecisionResponse, "answers"> & {
  readonly answers: DecisionAnswersFor<Questions>
}
pub const request_SOURCE: &str = r#"<const Model extends DecisionModel, const Questions extends DecisionQuestions>(
  input: DecisionRequestInput<Model, Questions>,
): DecisionRequest<Model, Questions> => ({
  ...input,
  input: isParts(input.input) ? input.input.map(decisionPart) : [{ type: "json", value: input.input }],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Effect.Effect<DecisionResponseFor<Questions>, AIError, AI.Service>
export function generate(input: DecisionRequestInput)).
pub fn generate(_input: String /* DecisionRequestInput<Model */, _Questions_: String) {
    // return tryRequest(() => {
    //     const normalized = request(input)
    //     validate(normalized)
    //     return normalized
    //   }).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.decision.generate(request))))
}
pub fn generate(_input: DecisionRequestInput) {
    // return tryRequest(() => {
    //     const normalized = request(input)
    //     validate(normalized)
    //     return normalized
    //   }).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.decision.generate(request))))
}
pub const Decision_SOURCE: &str = r#"{
  request,
  generate,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------

/** A media part as input: `media` may be plain data, with `mediaType` naming its type when the content can't. */
/** A plain object is one `json` part. */
// ---------------------------------------------------------------------------
// Questions
// ---------------------------------------------------------------------------

/** Choice values are typed: `true` and `"true"` are different values. */
// Only what makes a request meaningless is checked here; counts and sizes are the host's to enforce.
const DecisionQuestionList = Schema.Array(DecisionQuestion).pipe(
  Schema.refine((x): x is typeof x => x.length > 0, { message: "Decision questions must not be empty" }),
  Schema.refine((x): x is typeof x => new Set(x.map((question) => question.name)).size === x.length, {
    message: "Decision question names must be unique",
  }),
)

// ---------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------

const Probability = Schema.Number.check(Schema.isBetween({ minimum: 0, maximum: 1 }))

/** `score` is the probability-weighted level index; `probabilities` has one entry per level. */
/** Why a question has no answer; hosts may report reasons beyond these. */
/** This one question has no answer; the other answers still came back. */
type ChoiceValueOf<Question> = Question extends { readonly choices: ReadonlyArray<{ readonly value: infer Value }> }
  ? Value
  : never

/** One answer per question, in question order. */
// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

/** What a decision model's route does; `DecisionRoute.make(...).model(...)` builds one from a protocol. */


/** Host quirks a protocol adapts to, like `LanguageModelCompatibility` for language models. */
es`, `audio`, `videos`).
     */
    mediaInput: Schema.optional(Schema.Literals(["assets", "state", "root"])),
  },
) {}

export namespace DecisionModelCompatibility {
  export type Input = DecisionModelCompatibility | ConstructorParameters<typeof DecisionModelCompatibility>[0]

  export const make = (input: Input) =>
    input instanceof DecisionModelCompatibility ? input : new DecisionModelCompatibility(input)
}



export namespace DecisionModel {
  export interface Input<Options extends DecisionOptions = DecisionOptions> {
    readonly id: ModelID
    readonly provider: ProviderID
    readonly route: DecisionModelRoute<Options>
    readonly transport?: TransportOptions
    readonly compatibility?: DecisionModelCompatibility
    readonly providerOptions?: ProviderOptions
  }

  export interface MakeInput<Options extends DecisionOptions = DecisionOptions>
    extends Omit<Input<Options>, "id" | "provider"> {
    readonly id: string | ModelID
    readonly provider: string | ProviderID
  }
}

// ---------------------------------------------------------------------------
// Request and response
// ---------------------------------------------------------------------------

const DecisionRequestSchema = Schema.Struct({
  model: DecisionModelSchema,
  input: Schema.Array(DecisionPart),
  questions: DecisionQuestionList,
  providerOptions: Schema.optional(ProviderOptions),
})

/** A normalized decision request, the plain object `ai.decision.request(...)` returns. */


/** Input accepted by `ai.decision.request` and `generate`. A `DecisionRequest` is also a valid input. */


/** What decision hosts report; their raw usage stays in the response's `providerMetadata`. */
) {}

) {}

// ---------------------------------------------------------------------------
// Call API
// ---------------------------------------------------------------------------

/** Normalize decision request input into a plain `DecisionRequest`; a plain object `input` becomes one `json` part. */
const validate = Schema.decodeUnknownSync(DecisionRequestSchema)

// `Array.isArray` doesn't narrow a readonly array union, so the object branch would keep the parts type.
const isParts = (input: DecisionInput): input is ReadonlyArray<DecisionPartInput> => Array.isArray(input)

const decisionPart = (part: DecisionPartInput): DecisionPart => {
  if (part.type !== "media") return part
  const { mediaType, ...rest } = part
  return { ...rest, media: Media.make(part.media, mediaType) }
}"#;
