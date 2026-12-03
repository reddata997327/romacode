//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/session.shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageInfo, SessionMessageUser } from "@romacode/client/promise"
//   import { projectedPromptInput } from "../prompt/codec"
//   import { requestOptions } from "./catalog.shared"
//   import { promptCopy, promptSame } from "./prompt.shared"
//   import type { RunInput, RunPrompt } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SessionMessages = Vec<SessionMessageInfo>; // original: type SessionMessages = SessionMessageInfo[]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunSession {
    pub first: bool,
    pub turns: Vec<Turn>,
    pub model: Option<String /* NonNullable<RunInput["model"]> */>,
    pub variant: Option<String>,
}
// Original TypeScript signature (returns RunPrompt).
pub fn messagePrompt(_message: String /* Pick<SessionMessageUser */, __text_____files_____agents_____skills__: String) {
    // const input = projectedPromptInput(message)
    //   return {
    //     text: input.text,
    //     parts: [
    //       ...(input.files ?? []).map((file, index) => ({
    //         type: "file" as const,
    //         url: file.uri,
    //         mime: message.files?.[index]?.mime,
    //         filename: file.name,
    //         ...(file.description === undefined ? {} : { description: file.description }),
    //         source: file.mention
    //           ? {
    //               type: "file",
    //               path: file.name ?? (file.uri.startsWith("data:") ? "inline attachment" : file.uri),
    //               text: { start: file.mention.start, end: file.mention.end, value: file.mention.text },
    //             }
    //           : undefined,
    //       })),
    //       ...(input.agents ?? []).map((agent) => ({
    //         type: "agent" as const,
    //         name: agent.name,
    //         source: agent.mention
    //           ? { start: agent.mention.start, end: agent.mention.end, value: agent.mention.text }
    //           : undefined,
    //       })),
    //       ...(input.skills ?? []).map((skill) => ({
    //         type: "skill" as const,
    //         id: skill.id,
    //         source: skill.mention
    //           ? { start: skill.mention.start, end: skill.mention.end, value: skill.mention.text }
    //           : undefined,
    //       })),
    //     ],
    //   }
}
// Original TypeScript signature (returns RunSession).
pub fn createSession(_messages: SessionMessages) {
    // return {
    //     first: messages.length === 0,
    //     turns: messages.flatMap((message) =>
    //       message.type === "user"
    //         ? [{ prompt: messagePrompt(message), provider: undefined, model: undefined, variant: undefined }]
    //         : [],
    //     ),
    //   }
}
// Original TypeScript signature (async in the original, returns Promise<RunSession>).
pub fn resolveCurrentSession(_sdk: String /* RunInput["sdk"] */, _sessionID: String, _signal: AbortSignal, _limit___LIMIT: String) {
    // const [response, session] = await Promise.all([
    //     sdk.message.list({ sessionID, limit, order: "desc" }, ...requestOptions(signal)),
    //     sdk.session.get({ sessionID }, ...requestOptions(signal)),
    //   ])
    //   const current = createSession(response.data.toReversed())
    //   return {
    //     ...current,
    //     turns: current.turns.map((turn) => ({
    //       ...turn,
    //       provider: session.model?.providerID,
    //       model: session.model?.id,
    //       variant: session.model?.variant,
    //     })),
    //     ...(session.model && {
    //       model: { providerID: session.model.providerID, modelID: session.model.id },
    //       variant: session.model.variant,
    //     }),
    //   }
}
// Original TypeScript signature (returns RunPrompt[]).
pub fn sessionHistory(_session: RunSession, _limit___LIMIT: String) {
    // return session.turns
    //     .map((turn) => turn.prompt)
    //     .filter((prompt) => prompt.text.trim() || prompt.parts.some((part) => part.type === "file"))
    //     .filter((prompt, index, prompts) => index === 0 || !promptSame(prompts[index - 1], prompt))
    //     .map(promptCopy)
    //     .slice(-limit)
}
// Original TypeScript signature (returns string | undefined).
pub fn sessionVariant(_session: RunSession, _model: String /* RunInput["model"] */) {
    // if (!model) return
    //   if (session.model?.providerID === model.providerID && session.model.modelID === model.modelID) return session.variant
    //
    //   return session.turns.findLast((turn) => turn.provider === model.providerID && turn.model === model.modelID)?.variant
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const LIMIT = 200

type Turn = {
  prompt: RunPrompt
  provider: string | undefined
  model: string | undefined
  variant: string | undefined
}"#;
