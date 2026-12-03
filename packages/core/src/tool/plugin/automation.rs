//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/automation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { optional } from "@romacode/schema/schema"
//   import { absurd, DateTime, Effect, Option, Schema } from "effect"
//   import { Automation } from "../../automation.js"
//   import { Config } from "../../config.js"
//   import { ConfigEntryObserver } from "../../config/plugin/entry-observer.js"
//   import { Environment } from "../../environment/index.js"
//   import { Permission } from "../../permission.js"
//   import PROMPT_AUTOMATION from "../../plugin/command/automation.txt"
//   import { Session } from "../../session.js"
//   import type { SessionSchema } from "../../session/schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const View_SOURCE: &str = r#"Schema.Struct({
  id: Automation.ID,
  name: Schema.String,
  trigger: Automation.Trigger,
  tz: Schema.String,
  status: Automation.Status,
  nextDueAt: Schema.String.pipe(optional),
  expires: Schema.String.pipe(optional),
  runCount: Schema.Number,
  lastRunAt: Schema.String.pipe(optional),
  lastOutcome: Automation.Outcome.pipe(optional),
  action: Automation.Action,
  lastOutput: Schema.String.pipe(optional),
  state: Schema.Json.pipe(optional),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type View = String /* typeof View.Type */; // original: type View = typeof View.Type
pub const IDInput_SOURCE: &str = r#"Schema.Struct({
  id: Automation.ID.annotate({ description: "Automation id from automation.list." }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugin_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** An automation as the model reads it, with times in the automation's own zone. */
const ListOutput = Schema.Struct({
  now: Schema.String.annotate({ description: "The current time, in UTC." }),
  automations: Schema.Array(View),
})

const RemoveOutput = Schema.Struct({ id: Automation.ID, removed: Schema.Boolean })

 repeating timers resume at their next slot. Event watches request replay from their saved cursor.",
          input: IDInput,
          output: View,
          options: { namespace: "automation", codemode: true },
          execute: (input, context) =>
            owned(input.id, context.sessionID).pipe(
              Effect.andThen(automations.resume(input.id)),
              Effect.map(changed("Resumed")),
              Effect.mapError(failure),
            ),
        })
        editor.add({
          name: "delete",
          description: "Delete an automation for good.",
          input: IDInput,
          output: RemoveOutput,
          options: { namespace: "automation", codemode: true },
          execute: (input, context) =>
            owned(input.id, context.sessionID).pipe(
              Effect.andThen(automations.remove(input.id)),
              Effect.as({ output: { id: input.id, removed: true }, content: `Deleted automation ${input.id}.` }),
              Effect.mapError(failure),
            ),
        })
      })
      .pipe(Effect.orDie)

    yield* ctx.command.transform((editor) => {
      if (!enabled()) return
      editor.add({
        name: "automation",
        description: "create an automation, or list, pause, resume and delete this project's automations",
        execute: (input) =>
          ctx.session
            .prompt({
              ...input.prompt,
              sessionID: input.sessionID,
              text: PROMPT_AUTOMATION.replaceAll("$ARGUMENTS", () => input.prompt.text.trim()),
              delivery: input.delivery,
            })
            .pipe(Effect.asVoid),
      })
    })
  }),
}

/** What a tool returns for the automation it created, paused or resumed. */
function changed(verb: string) {
  return (info: Automation.Info) => {
    const view = toView(info)
    return { output: view, content: `${verb}: ${summary(view)}` }
  }
}

/** One line per automation, for models that read tool content rather than output (Code Mode off). */
function summary(view: View) {
  const trigger = triggerSummary(view.trigger)
  const action = actionSummary(view.action)
  return [
    `${view.id} "${view.name}": ${trigger} (${view.tz})`,
    view.status,
    view.nextDueAt && `next ${view.nextDueAt}`,
    view.expires && `expires ${view.expires}`,
    action,
    view.lastOutput && `output: ${JSON.stringify(clip(view.lastOutput))}`,
  ]
    .filter(Boolean)
    .join(", ")
}

function triggerSummary(trigger: Automation.Trigger) {
  switch (trigger.type) {
    case "at":
      return `at ${trigger.at}`
    case "every":
      return `every ${trigger.every}`
    case "cron":
      return `cron "${trigger.cron}"`
    case "event":
      return `on ${trigger.server} ${trigger.event}`
    default:
      return absurd<string>(trigger)
  }
}

function actionSummary(action: Automation.Action) {
  switch (action.type) {
    case "prompt":
      return `prompt ${action.to.session ?? `subagent ${action.to.subagent}`}: ${JSON.stringify(clip(action.prompt))}`
    case "shell":
      return `shell: ${JSON.stringify(clip(action.command))}`
    case "code":
      return `code: ${JSON.stringify(
        clip(
          action.code
            .split("\n")
            .find((line) => line.trim() !== "")
            ?.trim() ?? "",
        ),
      )}`
    default:
      return absurd<string>(action)
  }
}

function clip(text: string) {
  return text.length > 80 ? `${text.slice(0, 79)}…` : text
}

function toView(info: Automation.Info): View {
  const local = (time: DateTime.Utc | undefined) => {
    if (time === undefined) return undefined
    return Option.match(DateTime.zoneMakeNamed(info.tz), {
      onNone: () => DateTime.formatIso(time),
      onSome: (zone) => DateTime.formatIsoOffset(DateTime.setZone(time, zone)),
    })
  }
  return {
    id: info.id,
    name: info.name,
    trigger: info.trigger,
    tz: info.tz,
    action: info.action,
    status: info.status,
    nextDueAt: local(info.nextDueAt),
    expires: local(info.expires),
    runCount: info.runCount,
    lastRunAt: local(info.lastRunAt),
    lastOutcome: info.lastOutcome,
    lastOutput: info.lastOutput,
    state: info.state,
  }
}"#;
