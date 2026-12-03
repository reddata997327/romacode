//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/form.shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FormAnswer, FormField, FormInfo, FormValue } from "@romacode/client/promise"
//   import {
//   import type { FormAnswerField } from "../util/form"
//   import type { FormReply, MiniFormRequest } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormBodyState {
    pub formID: String,
    pub field: f64,
    pub answers: String /* Record<string, FormValue | undefined> */,
    pub custom: String /* Record<string, string> */,
    pub selected: f64,
    pub editing: bool,
    pub externalReady: String /* Record<string, boolean> */,
    pub submitting: bool,
    pub error: String,
}
// Original TypeScript signature (returns FormBodyState).
pub fn createFormBodyState(_form: FormInfo) {
    // const initial = formInitialValues(form.fields)
    //   return {
    //     formID: form.id,
    //     field: 0,
    //     answers: initial.answers,
    //     custom: initial.custom,
    //     selected: formSelected(form.fields[0], initial.answers[form.fields[0]?.key ?? ""]),
    //     editing: formTextual(form.fields[0]),
    //     externalReady: {},
    //     submitting: false,
    //     error: "",
    //   }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSync(_state: FormBodyState, _form: FormInfo) {
    // return state.formID === form.id ? state : createFormBodyState(form)
}
// Original TypeScript signature (returns string | undefined).
pub fn formUnsupported(_form: FormInfo) {
    // if (!Array.isArray(form.fields) || form.fields.length === 0) return "This form has no supported fields."
    //   for (const field of form.fields as ReadonlyArray<FormField | Record<string, unknown>>) {
    //     if (!field || typeof field !== "object" || typeof field.type !== "string") return "This form uses an unknown field."
    //     if (!("key" in field) || typeof field.key !== "string") return "This form uses an invalid field."
    //     if ("when" in field && Array.isArray(field.when) && field.when.length > 0)
    //       return "Conditional forms are not supported in Mini yet."
    //     if (field.type === "string" && "pattern" in field && field.pattern !== undefined)
    //       return "Pattern-constrained forms are not supported in Mini yet."
    //     if (!["string", "number", "integer", "boolean", "multiselect", "external"].includes(field.type))
    //       return `Field type ${field.type} is not supported in Mini yet.`
    //   }
}
pub fn formCurrent(_form: FormInfo, _state: FormBodyState) {
    // return form.fields[state.field]
}
pub fn formConfirm(_form: FormInfo, _state: FormBodyState) {
    // return state.field >= form.fields.length
}
pub fn formSingle(_form: FormInfo) {
    // if (form.fields.length !== 1) return false
    //   const field = form.fields[0]
    //   return (
    //     field?.type === "boolean" ||
    //     field?.type === "number" ||
    //     field?.type === "integer" ||
    //     field?.type === "external" ||
    //     field?.type === "string"
    //   )
}
pub fn formPlaceholder(_field: FormField) {
    // if (field?.type === "string") return field.placeholder ?? "Type your answer"
    //   return "Enter a number"
}
// Original TypeScript signature (returns FormBodyState).
pub fn formMove(_state: FormBodyState, _form: FormInfo, _direction: String /* -1 | 1 */) {
    // const field = formCurrent(form, state)
    //   const total = formRows(field).length + (formCustom(field) ? 1 : 0)
    //   if (total === 0) return state
    //   return { ...state, selected: (state.selected + direction + total) % total, error: "" }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSetSelected(_state: FormBodyState, _selected: f64) {
    // return { ...state, selected, error: "" }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSetSubmitting(_state: FormBodyState, _submitting: bool, _error_____: String) {
    // return { ...state, submitting, error }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSetError(_state: FormBodyState, _error: String) {
    // return { ...state, error, submitting: false }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSetExternalReady(_state: FormBodyState, _key: String) {
    // return { ...state, externalReady: { ...state.externalReady, [key]: true }, error: "" }
}
pub fn formInput(_state: FormBodyState, _field: FormField) {
    // if (!field || field.type === "external") return ""
    //   return state.custom[field.key] ?? formDisplay(field, state.answers[field.key])
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSetDraft(_state: FormBodyState, _field: FormField, _value: String) {
    // if (!field || field.type === "external") return state
    //   return { ...state, custom: { ...state.custom, [field.key]: value } }
}
// Original TypeScript signature (returns string | undefined).
pub fn formValidate(_form: FormInfo, _state: FormBodyState) {
    // const unsupported = formUnsupported(form)
    //   if (unsupported) return unsupported
    //   for (const field of form.fields) {
    //     if (field.type === "external") {
    //       if (state.answers[field.key] !== true) return `Acknowledge ${formLabel(field)}`
    //       continue
    //     }
    //     const invalid = formValidateValue(field, state.answers[field.key])
    //     if (invalid) return `${formLabel(field)}: ${invalid}`
    //   }
}
// Original TypeScript signature (returns FormAnswer | undefined).
pub fn formAnswer(_form: FormInfo, _state: FormBodyState) {
    // if (formValidate(form, state)) return
    //   return Object.fromEntries(
    //     form.fields.flatMap((field) => {
    //       const value = state.answers[field.key]
    //       return value === undefined ? [] : [[field.key, value] as const]
    //     }),
    //   )
}
// Original TypeScript signature (returns FormReply | undefined).
pub fn formReply(_form: MiniFormRequest, _state: FormBodyState) {
    // const answer = formAnswer(form, state)
    //   if (!answer) return
    //   return { sessionID: form.sessionID, formID: form.id, answer, location: form.location }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formSetField(_state: FormBodyState, _form: FormInfo, _index: f64) {
    // const bounded = Math.max(0, Math.min(form.fields.length, index))
    //   const field = form.fields[bounded]
    //   return {
    //     ...state,
    //     field: bounded,
    //     selected: formSelected(field, field ? state.answers[field.key] : undefined),
    //     editing: formTextual(field),
    //     error: "",
    //   }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formPick(_state: FormBodyState, _form: FormInfo) {
    // const field = formCurrent(form, state)
    //   if (!field || field.type === "external" || formTextual(field)) return state
    //   const rows = formRows(field)
    //   if (state.selected === rows.length && formCustom(field)) return formSetEditing(state, true)
    //   const row = rows[state.selected]
    //   if (!row) return state
    //   if (field.type === "multiselect") {
    //     return {
    //       ...state,
    //       answers: { ...state.answers, [field.key]: formToggleMultiselect(state.answers[field.key], String(row.value)) },
    //       error: "",
    //     }
    //   }
    //   const next = {
    //     ...state,
    //     answers: { ...state.answers, [field.key]: row.value },
    //     error: "",
    //   }
    //   return formSetField(next, form, formSingle(form) ? state.field : state.field + 1)
}
// Original TypeScript signature (returns FormBodyState).
pub fn formCommitInput(_state: FormBodyState, _form: FormInfo, _text: String) {
    // const field = formCurrent(form, state)
    //   if (!field || field.type === "external" || field.type === "boolean") return state
    //   const input = text.trim()
    //   const value = !input ? undefined : field.type === "number" || field.type === "integer" ? Number(input) : input
    //   if (field.type === "multiselect") {
    //     const values = formSetMultiselectCustom(state.answers[field.key], state.custom[field.key], input)
    //     const invalid = formValidateValue(field, values)
    //     if (invalid) return formSetError(state, invalid)
    //     return {
    //       ...state,
    //       answers: { ...state.answers, [field.key]: values },
    //       custom: { ...state.custom, [field.key]: input },
    //       editing: false,
    //       error: "",
    //     }
    //   }
    //   const invalid = formValidateValue(field, value)
    //   if (invalid) return formSetError(state, invalid)
    //   return {
    //     ...state,
    //     answers: { ...state.answers, [field.key]: value },
    //     custom: { ...state.custom, [field.key]: typeof value === "string" ? value : input },
    //     editing: false,
    //     error: "",
    //   }
}
// Original TypeScript signature (returns FormBodyState).
pub fn formAcknowledge(_state: FormBodyState, _form: FormInfo) {
    // const field = formCurrent(form, state)
    //   if (field?.type !== "external" || !state.externalReady[field.key]) return state
    //   const next = {
    //     ...state,
    //     answers: { ...state.answers, [field.key]: true },
    //     error: "",
    //   }
    //   return formSetField(next, form, formSingle(form) ? state.field : state.field + 1)
}
pub fn formDisplay(_field: FormAnswerField, _value: FormValue) {
    // return formDisplayValue(field, value, "")
}
pub fn formErrorMessage(_error: String) {
    // if (typeof error === "string" && error.trim()) return error
    //   if (error && typeof error === "object") {
    //     const message = "message" in error ? error.message : undefined
    //     if (typeof message === "string" && message.trim()) return message
    //     const tag = "_tag" in error ? error._tag : undefined
    //     if (typeof tag === "string" && tag.trim()) return tag
    //   }
    //   return "Form request failed"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { formCustom, formLabel, formRows, formTextual, formValidateValue }



















function formSetEditing(state: FormBodyState, editing: boolean): FormBodyState {
  return { ...state, editing, error: "" }
}"#;
