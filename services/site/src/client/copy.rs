//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/copy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { copyWithFeedback } from "~/component/site/copy-feedback"
//   import { checkPath, copyPath } from "~/component/site/icon-paths"
//   import { t } from "./dom"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn copied(_button: HTMLElement, _write: String /* () => Promise<unknown> */, _live: String /* Element | null */) {
    // const icon = button.querySelector<SVGPathElement>(`path[d="${copyPath}"], path[d="${checkPath}"]`)
    //   return copyWithFeedback(button, write, t("site.action.copied"), "", live ?? null, (check) => {
    //     icon?.setAttribute("d", check ? checkPath : copyPath)
    //     if (check) icon?.setAttribute("stroke-linecap", "square")
    //     if (!check) icon?.removeAttribute("stroke-linecap")
    //   })
}
pub fn copyUrl(_url: String) {
    // return navigator.clipboard.write([
    //     new ClipboardItem({
    //       "text/plain": fetch(url)
    //         .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
    //         .then((text) => new Blob([text], { type: "text/plain" })),
    //     }),
    //   ])
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Copies with feedback in place (copy-feedback.ts), saying "Copied" in `live` if there is one, with
 * the button's copy icon drawn as a check meanwhile.
 */


/** Copies the text a URL serves, keeping the click's user activation while it loads (Safari needs it). */"#;
