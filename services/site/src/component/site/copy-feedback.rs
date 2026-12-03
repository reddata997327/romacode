//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/copy-feedback.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn copyWithFeedback(_button: HTMLElement, _write: String /* () => Promise<unknown> */, _copied: String, _failed_____: String, _live___button_nextElementSibling__matches___aria_live______button_nextElementSibling___null: String, _draw: String /* (copied: boolean) => void */) {
    // const run = String(Number(button.dataset.run ?? 0) + 1)
    //   button.dataset.run = run
    //   // The state the button rests in (CopyButton's "idle"), or none.
    //   const idle = (button
}
pub fn copyHeadingLinks(_copied: String, _failed: String) {
    // document.addEventListener("click", (event) => {
    //     const heading = (event.target as Element).closest?.<HTMLElement>("[data-heading-id]")
    //     if (!heading) return
    //     const id = heading.dataset.headingId
    //     history.replaceState(history.state, "", `#${id}`)
    //     void copyWithFeedback(
    //       heading,
    //       () => navigator.clipboard.writeText(`${location.origin}${location.pathname}#${id}`),
    //       copied,
    //       failed,
    //     )
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Copy with feedback in place (DESIGN.md), with no Solid, for the pages that never hydrate: the static
// pages and their islands (src/client/copy.ts) and the docs (src/docs/client.ts). The components
// render the same from signals (CopyButton in code-frame.tsx, HeadingLink in on-this-page.tsx).

/**
 * Copies, then marks `button` with data-state "copied" (or "failed") for 1.5s, and says `copied` (or
 * `failed`) in `live` (by default the live region right after the button) if there is one. `draw`
 * hears when "copied" starts and ends (the static pages' buttons draw their copy icon as a check
 * meanwhile; the docs' have no icon). A later copy from the same button owns the mark; the state the
 * button rests in comes back after.
 */
dataset.idle ??= button.dataset.state ?? "")
  const state = await Promise.resolve()
    .then(write)
    .then(
      () => "copied",
      () => "failed",
    )
  button.dataset.state = state
  if (state === "copied") draw?.(true)
  if (live) live.textContent = state === "copied" ? copied : failed
  await new Promise((done) => setTimeout(done, 1500))
  if (button.dataset.run !== run) return
  if (idle) button.dataset.state = idle
  if (!idle) delete button.dataset.state
  draw?.(false)
  if (live) live.textContent = ""
}

/**
 * Heading links (HeadingLink): a click copies the section's address and puts it in the address bar,
 * and the live region after the link says `copied` (or `failed`).
 */"#;
