//! Rust counterpart of the TypeScript module `romacode/packages/core/src/config/plugin/skill-file.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { isRecord } from "@romacode/util/record"
//   import { Result, Schema, type SchemaIssue, SchemaParser } from "effect"
//   import { ConfigMarkdown } from "../markdown.js"
//   import { AbsolutePath } from "../../schema.js"
//   import { Skill } from "../../skill.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ParseResult = String /* | { readonly _tag: "Parsed" */; // original: type ParseResult = | { readonly _tag: "Parsed"
// Original TypeScript signature (returns ParseResult).
pub fn parse(_directory: String, _filepath: String, _content: String) {
    // const markdown = ConfigMarkdown.parseOption(content)
    //   if (!markdown) return { _tag: "Skipped", reason: "markdown" }
    //   const decoded = decodeFrontmatter(markdown.data)
    //   if (Result.isFailure(decoded)) return { _tag: "Skipped", reason: "frontmatter", issue: decoded.failure }
    //   const frontmatter = decoded.success
    //   const id =
    //     path.dirname(filepath) === directory && path.basename(filepath) !== "SKILL.md"
    //       ? path.basename(filepath, ".md")
    //       : path.basename(path.dirname(filepath))
    //   const romacodeAutoinvoke = metadataBoolean(frontmatter.metadata, "romacode/autoinvoke")
    //   const disableModelInvocation = booleanValue(frontmatter["disable-model-invocation"])
    //   const autoinvoke = romacodeAutoinvoke ?? (disableModelInvocation ? false : undefined)
    //   return {
    //     _tag: "Parsed",
    //     skill: {
    //       id: Skill.ID.make(id),
    //       name: Skill.Name.make(frontmatter.name ?? id),
    //       ...(frontmatter.description === undefined ? {} : { description: frontmatter.description }),
    //       ...(autoinvoke === undefined ? {} : { autoinvoke }),
    //       path: AbsolutePath.make(filepath),
    //       content: markdown.content,
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Frontmatter = Schema.Struct({
  name: Schema.String.pipe(Schema.optional),
  description: Schema.String.pipe(Schema.optional),
  metadata: Schema.Unknown.pipe(Schema.optional),
  "disable-model-invocation": Schema.Unknown.pipe(Schema.optional),
})
const decodeFrontmatter = SchemaParser.decodeUnknownResult(Frontmatter)

 readonly skill: Skill.Info }
  | { readonly _tag: "Skipped"; readonly reason: "markdown" }
  | { readonly _tag: "Skipped"; readonly reason: "frontmatter"; readonly issue: SchemaIssue.Issue }

const metadataBoolean = (metadata: unknown, key: string) => {
  if (!isRecord(metadata)) return undefined
  return booleanValue(metadata[key])
}

const booleanValue = (value: unknown) => {
  if (typeof value === "boolean") return value
  if (typeof value === "number") return value === 1 ? true : value === 0 ? false : undefined
  if (typeof value !== "string") return undefined
  const normalized = value.trim().toLowerCase()
  if (["true", "yes", "on", "1"].includes(normalized)) return true
  if (["false", "no", "off", "0"].includes(normalized)) return false
  return undefined
}"#;
