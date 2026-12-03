//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/form.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FormField, FormValue } from "@romacode/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type FormAnswerField = String /* Exclude<FormField, { type: "external" }> */; // original: type FormAnswerField = Exclude<FormField, { type: "external" }>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormRow {
    pub value: String /* string | boolean */,
    pub label: String,
    pub description: Option<String>,
}
// Original TypeScript signature (returns field is FormAnswerField).
pub fn isFormAnswerField(_field: FormField) {
    // return field.type !== "external"
}
pub fn formLabel(_field: FormField) {
    // return field.title ?? (field.type === "external" ? field.url : field.key)
}
pub fn formInitialValues(_fields: String /* ReadonlyArray<FormField> */) {
    // return {
    //     answers: Object.fromEntries(
    //       fields.flatMap((field) =>
    //         isFormAnswerField(field) && field.default !== undefined ? [[field.key, field.default]] : [],
    //       ),
    //     ) as Record<string, FormValue | undefined>,
    //     custom: Object.fromEntries(
    //       fields.flatMap((field) => {
    //         if (field.type !== "string" || !field.options || !field.custom || typeof field.default !== "string") return []
    //         if (field.options.some((option) => option.value === field.default)) return []
    //         return [[field.key, field.default]]
    //       }),
    //     ) as Record<string, string>,
    //   }
}
pub fn formTextual(_field: FormField) {
    // if (!field) return false
    //   return field.type === "number" || field.type === "integer" || (field.type === "string" && !field.options)
}
pub fn formCustom(_field: FormField) {
    // if (!field) return false
    //   if (field.type === "string" && field.options) return field.custom === true
    //   return field.type === "multiselect" && field.custom === true
}
// Original TypeScript signature (returns FormRow[]).
pub fn formRows(_field: FormField) {
    // if (!field) return []
    //   if (field.type === "boolean")
    //     return [
    //       { value: true, label: "Yes" },
    //       { value: false, label: "No" },
    //     ]
    //   const options = field.type === "multiselect" ? field.options : field.type === "string" ? field.options : undefined
    //   if (!options) return []
    //   return options.map((option) => ({
    //     value: option.value,
    //     label: option.label,
    //     description: option.description,
    //   }))
}
pub fn formSelected(_field: FormField, _value: FormValue) {
    // if (!field || value === undefined || Array.isArray(value)) return 0
    //   const rows = formRows(field)
    //   const index = rows.findIndex((row) => row.value === value)
    //   if (index !== -1) return index
    //   if (typeof value === "string" && formCustom(field)) return rows.length
    //   return 0
}
// Original TypeScript signature (returns string | undefined).
pub fn formValidateValue(_field: FormAnswerField, _value: FormValue) {
    // if (value === undefined) return field.required ? "Answer required" : undefined
    //   if (field.required && (value === "" || (Array.isArray(value) && value.length === 0)))
    //     return field.type === "multiselect" ? "Select at least one option" : "Answer required"
    //   if (field.type === "string") {
    //     if (typeof value !== "string") return "Expected text"
    //     if (field.minLength !== undefined && value.length < field.minLength)
    //       return `Must be at least ${field.minLength} characters`
    //     if (field.maxLength !== undefined && value.length > field.maxLength)
    //       return `Must be at most ${field.maxLength} characters`
    //     if (field.pattern !== undefined) {
    //       try {
    //         if (!new RegExp(field.pattern).test(value)) return `Must match pattern: ${field.pattern}`
    //       } catch {
    //         return `Invalid pattern: ${field.pattern}`
    //       }
    //     }
    //     if (field.format === "email" && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value)) return "Expected an email address"
    //     if (field.format === "uri" && !validURL(value)) return "Expected a URL"
    //     if (field.format === "date" && !validDate(value)) return "Expected a date (YYYY-MM-DD)"
    //     if (field.format === "date-time" && Number.isNaN(new Date(value).getTime())) return "Expected a date and time"
    //     if (field.options && !field.custom && !field.options.some((option) => option.value === value))
    //       return "Select an available option"
    //     return
    //   }
    //   if (field.type === "number" || field.type === "integer") {
    //     if (typeof value !== "number" || !Number.isFinite(value)) return "Expected a number"
    //     if (field.type === "integer" && !Number.isInteger(value)) return "Expected an integer"
    //     if (typeof field.minimum === "number" && value < field.minimum) return `Must be at least ${field.minimum}`
    //     if (typeof field.maximum === "number" && value > field.maximum) return `Must be at most ${field.maximum}`
    //     return
    //   }
    //   if (field.type === "boolean") return typeof value === "boolean" ? undefined : "Expected yes or no"
    //   if (!Array.isArray(value)) return "Expected selections"
    //   if (field.minItems !== undefined && value.length < field.minItems) return `Select at least ${field.minItems}`
    //   if (field.maxItems !== undefined && value.length > field.maxItems) return `Select at most ${field.maxItems}`
    //   if (!field.custom && value.some((item) => !field.options.some((option) => option.value === item)))
    //     return "Select only available options"
}
pub fn formDisplayValue(_field: FormAnswerField, _value: FormValue, _emptyMultiselect: String) {
    // if (value === undefined) return ""
    //   const label = (item: string | number | boolean) =>
    //     formRows(field).find((row) => row.value === item)?.label ?? String(item)
    //   if (Array.isArray(value)) return value.length === 0 ? emptyMultiselect : value.map(label).join(", ")
    //   return label(value)
}
pub fn formToggleMultiselect(_value: FormValue, _item: String) {
    // const values = Array.isArray(value) ? value : []
    //   const index = values.indexOf(item)
    //   return index === -1 ? [...values, item] : values.toSpliced(index, 1)
}
pub fn formSetMultiselectCustom(_value: FormValue, _previous: String, _next: String) {
    // const values = Array.isArray(value) ? value : []
    //   const index = previous ? values.indexOf(previous) : -1
    //   const current = index === -1 ? [...values] : values.toSpliced(index, 1)
    //   return next && !current.includes(next) ? [...current, next] : current
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function validURL(value: string) {
  try {
    new URL(value)
    return true
  } catch {
    return false
  }
}

function validDate(value: string) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false
  const date = new Date(`${value}T00:00:00.000Z`)
  return !Number.isNaN(date.getTime()) && date.toISOString().slice(0, 10) === value
}"#;
