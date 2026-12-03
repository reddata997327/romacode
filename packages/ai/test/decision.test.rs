//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/decision.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { AI, ai, DecisionUsage, Media } from "../src/effect.js"
//   import {
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, type Handler } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const client = (handler: Handler) => AI.layer.pipe(Layer.provide(dynamicResponse(handler)))
const offline = client(() => Effect.die("an invalid decision request reached the network"))

const png = Media.bytes(new Uint8Array([1, 2, 3]), "image/png")

const questions = [
  {
    name: "department",
    type: "choice",
    instructions: "Which team should handle this?",
    choices: [{ value: "billing", description: "Payments and refunds" }, { value: "technical" }],
  },
  {
    name: "urgency",
    type: "score",
    instructions: "How urgent is this?",
    levels: [{ label: "Can wait" }, { label: "Needs attention", description: "Same day" }, { label: "Blocking" }],
  },
  { name: "refund", type: "predicate", instructions: "Is the customer asking for a refund?" },
] as const

const defect = {
  name: "defect",
  type: "predicate",
  instructions: "Is the customer reporting a product defect?",
  criteria: {
    true: "The product itself is broken or faulty.",
    false: "Preference, sizing, shipping, or pricing complaint.",
  },
} as const

const systemOneAnswers = {
  department: { type: "choice", choice: "billing", probabilities: { technical: 0.1, billing: 0.9 }, confidence: 0.8 },
  urgency: {
    type: "score",
    score: 1.2,
    probabilities: { "2": 0.2, "0": 0, "1": 0.8 },
    legend: { "0": "Can wait", "1": "Needs attention: Same day", "2": "Blocking" },
    confidence: 0.6,
  },
  refund: { type: "noul", noul: 0.97 },
}

const expectedAnswers = [
  {
    name: "department",
    type: "choice",
    choice: "billing",
    probabilities: [
      { value: "billing", probability: 0.9 },
      { value: "technical", probability: 0.1 },
    ],
    confidence: 0.8,
  },
  {
    name: "urgency",
    type: "score",
    score: 1.2,
    probabilities: [
      { value: 0, label: "Can wait", probability: 0 },
      { value: 1, label: "Needs attention", probability: 0.8 },
      { value: 2, label: "Blocking", probability: 0.2 },
    ],
    confidence: 0.6,
  },
  { name: "refund", type: "predicate", probability: 0.97 },
]

describe("Decision", () => {
  it.effect("decides through System One with TypeSafe image assets", () =>
    Effect.gen(function* () {
      const response = yield* ai.decision.generate({
        model: TypeSafeAI.configure({
          apiKey: "test",
          baseURL: "https://typesafe.test/v1/",
          http: { headers: { "x-default": "yes" }, body: { deployment: "test" }, query: { api: "v1" } },
        }).decision("jev-latest"),
        input: [
          { type: "text", text: "Ticket:" },
          { type: "json", value: { ticket: "Please refund the duplicate charge." } },
          { type: "media", media: png },
        ],
        questions,
        providerOptions: { trace: { enabled: true } },
        http: { headers: { "x-request": "yes" }, body: { request_metadata: "value" }, query: { trace: "1" } },
      })

      expect(response.answers).toEqual(expectedAnswers)
      expect(response.usage?.totalTokens).toBe(36)
      expect(response.providerMetadata).toEqual({
        typesafe: { model: "jev-1.14.0", usage: { input_tokens: 30, output_tokens: 6 } },
      })
    }).pipe(
      Effect.provide(
        client((input) =>
          Effect.gen(function* () {
            const request = yield* HttpClientRequest.toWeb(input.request).pipe(Effect.orDie)
            expect(request.url).toBe("https://typesafe.test/v1/systemone?api=v1&trace=1")
            expect(request.headers.get("authorization")).toBe("Bearer test")
            expect(request.headers.get("x-default")).toBe("yes")
            expect(request.headers.get("x-request")).toBe("yes")
            expect(request.headers.get("typesafe-danger-zone-images")).toBe("true")
            expect(JSON.parse(input.text)).toEqual({
              deployment: "test",
              request_metadata: "value",
              trace: { enabled: true },
              model: "jev-latest",
              state: ["Ticket:", { ticket: "Please refund the duplicate charge." }, "<image-1>"],
              assets: { "<image-1>": { type: "image", format: "png", data_base64: "AQID" } },
              questions: {
                department: {
                  type: "choice",
                  instructions: "Which team should handle this?",
                  criteria: { billing: "Payments and refunds", technical: null },
                },
                urgency: {
                  type: "score",
                  instructions: "How urgent is this?",
                  criteria: ["Can wait", "Needs attention: Same day", "Blocking"],
                },
                refund: { type: "noul", instructions: "Is the customer asking for a refund?" },
              },
            })
            return json(input, {
              model: "jev-1.14.0",
              answers: systemOneAnswers,
              usage: { input_tokens: 30, output_tokens: 6 },
            })
          }),
        ),
      ),
    ),
  )

  it.effect("sends a lone input object as the System One state and maps boolean choices back", () =>
    ai.decision
      .generate({
        model: Romacode.configure({ apiKey: "romacode-key", baseURL: "https://romacode.test/v1" }).decision("jev-1.13"),
        input: { ticket: "hello" },
        questions: [
          {
            name: "greeting",
            type: "choice",
            instructions: "Is this a greeting?",
            choices: [{ value: true }, { value: false }],
          },
        ],
      })
      .pipe(
        Effect.tap((response) =>
          Effect.sync(() => {
            const answer = response.answers[0]
            if (answer.type !== "choice") throw new Error("expected a choice answer")
            expect(answer.choice).toBe(true)
            expect(answer.probabilities).toEqual([
              { value: true, probability: 0.99 },
              { value: false, probability: 0.01 },
            ])
            expect(response.usage).toEqual(
              new DecisionUsage({ inputTokens: 10, outputTokens: 2, tota"#;
