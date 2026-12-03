//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/component/product-lockup.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./product-lockup.css"
//   import "@romacode/nav-menus/nav-menus.css"
//   import { installNavMenus } from "@romacode/nav-menus"
//   import { onCleanup, onMount } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ProductLockup(_props______href__string___nameLabel__string___homeLabel__string___link___path__string_____string__: String) {
    // onMount(() => onCleanup(installNavMenus({ link: props.link })))
    //
    //   return (
    //     <div data-component="product-lockup" data-nav-lockup>
    //       <a
    //         data-nav-logo
    //         href={props.link("/")}
    //         aria-label={props.homeLabel}
    //         title={props.homeLabel}
    //         aria-haspopup="menu"
    //         aria-expanded="false"
    //       >
    //         <svg viewBox="0 0 240 300" fill="none" aria-hidden="true">
    //           <path data-part="inner" d="M180 240H60V120H180V240Z" />
    //           <path data-part="code" d="M180 60H60V240H180V60ZM240 300H0V0H240V300Z" />
    //         </svg>
    //       </a>
    //       <a data-nav-name href={props.href} aria-label={props.nameLabel}>
    //         Data
    //       </a>
    //     </div>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The Romacode lockup, as on github.com/reddata997327/romacode and the Console: the Romacode mark, linking to the site's home (right-click
 * for the logo menu), then DATA, linking to the Data home. The logo menu and lockup styles come from packages/nav-menus.
 */"#;
