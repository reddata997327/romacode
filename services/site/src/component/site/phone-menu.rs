//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/phone-menu.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./phone-menu.css"
//   import type { JSX } from "solid-js"
//   import { useI18n } from "~/context/i18n"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn MenuToggle(_props: String /* { open: boolean; onToggle: () => void; ref?: (element: HTMLButtonElement) => void } */) {
    // const i18n = useI18n()
    //   return (
    //     <button
    //       ref={props.ref}
    //       type="button"
    //       data-component="menu-toggle"
    //       aria-expanded={props.open ? "true" : "false"}
    //       aria-controls="site-menu"
    //       aria-label={props.open ? i18n.t("site.closeMenu") : i18n.t("nav.openMenu")}
    //       onClick={() => props.onToggle()}
    //     >
    //       <span data-slot="line" />
    //       <span data-slot="line" />
    //     </button>
    //   )
}
pub fn MenuSheet(_props______open__boolean___onClose________void___children__JSX_Element___listRef____element__HTMLUListElement_____void___sortable___boolean__: String) {
    // const i18n = useI18n()
    //   return (
    //     <div data-component="site-menu-sheet" id="site-menu" data-open={props.open ? "" : undefined}>
    //       <div data-slot="backdrop" onClick={() => props.onClose()} />
    //       <nav
    //         data-slot="panel"
    //         aria-label={i18n.t("site.landmark.primary")}
    //         onClick={(event) => {
    //           if ((event.target as Element).closest("a")) props.onClose()
    //         }}
    //       >
    //         <ul ref={props.listRef} data-sortable={props.sortable ? "" : undefined}>
    //           {props.children}
    //         </ul>
    //       </nav>
    //     </div>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The small-screen header's menu button and the sheet it opens, shared by the site's top bar
 * (site.tsx) and the 404 arcade (arcade/chrome.tsx). The caller owns the open state, Escape and
 * returning focus to the button; the sheet closes itself on its backdrop and on a chosen link. The
 * static pages drive the same markup from src/client/menus.ts.
 */"#;
