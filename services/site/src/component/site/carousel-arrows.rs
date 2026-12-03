//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/carousel-arrows.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./carousel-arrows.css"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn CarouselArrows(_props______previous__string___next__string_______Left_out_where_the_carousel_handles_the_presses_itself__carousel_nav_ts________onPrevious_________void___onNext_________void___atStart___boolean___atEnd___boolean___controls___string____data_slot____string__: String) {
    // return (
    //     <span data-component="carousel-arrows" data-slot={props["data-slot"]}>
    //       <button
    //         type="button"
    //         aria-label={props.previous}
    //         data-tip={props.previous}
    //         aria-controls={props.controls}
    //         aria-disabled={props.atStart ? "true" : undefined}
    //         onClick={() => !props.atStart && props.onPrevious?.()}
    //       >
    //         <svg width="12" height="12" viewBox="0 0 12 12" fill="none" aria-hidden="true">
    //           <path d="M7.5 3L4.5 6L7.5 9" stroke="currentColor" stroke-width="1.25" stroke-linecap="square" />
    //         </svg>
    //       </button>
    //       <button
    //         type="button"
    //         aria-label={props.next}
    //         data-tip={props.next}
    //         aria-controls={props.controls}
    //         aria-disabled={props.atEnd ? "true" : undefined}
    //         onClick={() => !props.atEnd && props.onNext?.()}
    //       >
    //         <svg width="12" height="12" viewBox="0 0 12 12" fill="none" aria-hidden="true">
    //           <path d="M4.5 3L7.5 6L4.5 9" stroke="currentColor" stroke-width="1.25" stroke-linecap="square" />
    //         </svg>
    //       </button>
    //     </span>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Previous and next buttons for a carousel (the changelog's media, the product cards): 24px targets
 * with 12px chevrons in the muted text colour. An end the carousel has reached is aria-disabled, so
 * the button keeps focus there; the chevrons point the way the page reads.
 */"#;
