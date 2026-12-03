//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/remark-links.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsLinks {
    pub base: String,
    pub setBase: String,
    pub pages: String /* ReadonlySet<string> */,
    pub files: Vec<String /* readonly string */>,
}
pub fn docsLink(_url: String, _options: DocsLinks) {
    // if (!url.startsWith("/") || url.startsWith("//")) return
    //   const path = url.split(/[?#]/)[0].replace(/\/+$/, "")
    //   const slug = path.replace(/^\/+/, "")
    //   const base =
    //     slug === "" || slug === "index" || options.pages.has(slug)
    //       ? options.base
    //       : options.files.includes(slug.split("/")[0])
    //         ? options.setBase
    //         : undefined
    //   return base === undefined ? undefined : `${base.replace(/\/$/, "")}${url}`
}
pub fn remarkDocsLinks(_options: DocsLinks) {
    // return (tree: MarkdownNode) => {
    //     const visit = (node: MarkdownNode) => {
    //       if (node.type === "link" && node.url) node.url = docsLink(node.url, options) ?? node.url
    //       node.children?.forEach(visit)
    //     }
    //
    //     visit(tree)
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface MarkdownNode {
  type: string
  url?: string
  children?: MarkdownNode[]
}

/**
 * Where a root-relative link in a docs page goes: a docs page takes the page's language prefix, a
 * docs file stays under the English set base (assets and schemas are not translated), and every
 * other root-relative path (a site page, a path outside the docs) is left as written.
 */"#;
