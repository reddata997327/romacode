//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/lib/llms.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { latestDocs, type DocsSet } from "../config"
//   import { docsSections, type DocsSection } from "./navigation"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn renderLlmsTxt(_site: URL, _set: String /* DocsSet = latestDocs */, _navigation: String /* DocsSection[] = docsSections */) {
    // const root = new URL(set.base, site)
    //   const sections = navigation.flatMap((section) => [
    //     `## ${section.title}`,
    //     "",
    //     ...section.groups.flatMap((group) => [
    //       ...(group.title && group.title !== section.title ? [`### ${group.title}`, ""] : []),
    //       ...group.items.flatMap((item) => {
    //         // A page in another set (the V1 docs' Go and Console) is in that set's llms.txt.
    //         if (item.href) return []
    //         const path = item.slug === "index" ? "" : `${item.slug.replace(/\/index$/, "")}/`
    //         return [`- [${item.title}](${new URL(path, root)})`]
    //       }),
    //       "",
    //     ]),
    //   ])
    //
    //   return [
    //     ...(set.id === "latest"
    //       ? [
    //           "# Romacode V2 Documentation",
    //           "",
    //           "> Official documentation for using, configuring, and building with Romacode V2.",
    //         ]
    //       : [
    //           "# Romacode V1 Documentation",
    //           "",
    //           "> Documentation for Romacode V1. The latest docs, for Romacode V2, are at https://github.com/reddata997327/romacode/docs/llms.txt.",
    //         ]),
    //     "",
    //     ...sections,
    //   ].join("\n")
}
