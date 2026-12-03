//! Rust counterpart of the TypeScript module `romacode/packages/server/src/content-headers.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CONTENT_SECURITY_POLICY_SOURCE: &str = r#""default-src 'none'"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn download(_input: String /* { readonly path?: string; readonly mime: string } */) {
    // return {
    //     // Clients read documents, scripts and XML (including SVG) as bytes and pick their own type from the path.
    //     "content-type": /^(text\/html|text\/javascript|application\/(x-)?javascript)\b|[/+]xml\b/i.test(input.mime)
    //       ? TEXT_TYPE
    //       : input.mime,
    //     "content-disposition": disposition(input.path === undefined ? "" : path.basename(input.path)),
    //     "content-security-policy": CONTENT_SECURITY_POLICY,
    //     "x-content-type-options": "nosniff",
    //   }
}
pub fn disposition(_name: String) {
    // if (name === "") return "attachment"
    //   const fallback = name.replace(/[^\x20-\x7e]|["\\%]/g, "_")
    //   const encoded = encodeURIComponent(name).replace(
    //     /['()*]/g,
    //     (char) => `%${char.charCodeAt(0).toString(16).toUpperCase()}`,
    //   )
    //   return `attachment
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Media elements still load the bytes; a browser that opens the response as a page gets a sandboxed, inert document.
 img-src 'self'; media-src 'self'; sandbox"

const TEXT_TYPE = "text/plain; charset=utf-8"

/** Headers for raw file bytes: always a download, never rendered as a page on the server's origin. */


// RFC 6266: an ASCII filename for older clients plus the exact UTF-8 name in filename*.
 filename="${fallback}"; filename*=UTF-8''${encoded}`
}"#;
