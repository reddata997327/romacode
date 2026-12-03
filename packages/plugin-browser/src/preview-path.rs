//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/preview-path.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn previewPath(_path: String, _windows___false: String) {
    // return !/^[a-z]:\//i.test(path) && path.split("/").every((part) => !!part && part !== "." && part !== ".." &&
    //     !/[\\\u0000-\u001f]/.test(part) && (!windows || windowsPreviewSegment(part)))
}
pub fn windowsPreviewSegment(_part: String) {
    // return !/[:\\]|[. ]$|^(?:con(?:in\$|out\$)?|nul|prn|aux|com[1-9]|lpt[1-9])(?:\.|$)/i.test(part)
}
pub fn workspacePrefix(_session: String) {
    // return `workspace://${session.toLowerCase()}/`
}
pub fn remotePath(_address: String, _prefix: String, _windows___false: String) {
    // // A scheme and a session ID read the same in any case, and `workspacePrefix` writes them in lower case.
    //   if (address.slice(0, prefix.length).toLowerCase() !== prefix) return
    //   const encoded = address.slice(prefix.length).split(/[?#]/, 1)[0]
    //
    //   if (!encoded || /%(?:2f|5c)/i.test(encoded)) return
    //
    //   try {
    //     const path = decodeURIComponent(encoded)
    //
    //     return previewPath(path, windows) ? path : undefined
    //   } catch {
    //     return undefined
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Remote preview requests use portable workspace-relative segments, never a server or OS address. */




/** A stable, session-scoped display address with the file tree's relative path, never the API endpoint. */


/** Parse before URL normalization: reject alternate authorities, dot segments and encoded separators. */"#;
