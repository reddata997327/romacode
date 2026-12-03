//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/lib/openapi.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenApiSchema {
    pub _ref: Option<String>,
    pub type: Option<Vec<String /* string | string */>>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub format: Option<String>,
    pub deprecated: Option<bool>,
    pub enum: Option<Vec<String>>,
    pub const: Option<String>,
    pub default: Option<String>,
    pub anyOf: Option<Vec<OpenApiSchema>>,
    pub oneOf: Option<Vec<OpenApiSchema>>,
    pub allOf: Option<Vec<OpenApiSchema>>,
    pub items: Option<OpenApiSchema>,
    pub properties: Option<String /* Record<string, OpenApiSchema> */>,
    pub required: Option<Vec<String>>,
    pub additionalProperties: Option<String /* boolean | OpenApiSchema */>,
    pub pattern: Option<String>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub exclusiveMinimum: Option<f64>,
    pub exclusiveMaximum: Option<f64>,
    pub minLength: Option<f64>,
    pub maxLength: Option<f64>,
    pub minItems: Option<f64>,
    pub maxItems: Option<f64>,
}
pub type OpenApiContent = String /* Record<string, { schema?: OpenApiSchema }> */; // original: type OpenApiContent = Record<string, { schema?: OpenApiSchema }>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenApiParameter {
    pub name: String,
    pub in: String,
    pub description: Option<String>,
    pub required: Option<bool>,
    pub schema: Option<OpenApiSchema>,
}
pub type OpenApiOperation = String /* {
  tags?: string[]
  operationId?: string
  summary?: string
  description?: string
  parameters?: OpenApiParameter[]
  requestBody?: {
    description?: string
    required?: boolean
    content?: OpenApiContent
  }
  responses?: Record<string, { description?: string */; // original: type OpenApiOperation = {
  tags?: string[]
  operationId?: string
  summary?: string
  description?: string
  parameters?: OpenApiParameter[]
  requestBody?: {
    description?: string
    required?: boolean
    content?: OpenApiContent
  }
  responses?: Record<string, { description?: string
// Original TypeScript signature (returns string).
pub fn openApiSchemaLabel(_schema: OpenApiSchema) {
    // if (!schema) return "empty"
    //   if (schema.$ref) return schema.$ref.split("/").at(-1) ?? schema.$ref
    //   if (schema.enum) return schema.enum.map(formatOpenApiValue).join(" | ")
    //   if (schema.anyOf) return schema.anyOf.map(openApiSchemaLabel).join(" | ")
    //   if (schema.oneOf) return schema.oneOf.map(openApiSchemaLabel).join(" | ")
    //   if (schema.allOf) return schema.allOf.map(openApiSchemaLabel).join(" & ")
    //   const type = Array.isArray(schema.type) ? schema.type.join(" | ") : (schema.type ?? "object")
    //   if (type === "array") return `${openApiSchemaLabel(schema.items)}[]`
    //   return schema.format ? `${type}<${schema.format}>` : type
}
pub fn formatOpenApiValue(_value: String) {
    // return typeof value === "string" ? JSON.stringify(value) : JSON.stringify(value) ?? String(value)
}
