//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/surface.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn watchSurfaces(_marks: Vec<String /* () => HTMLElement */>) {
    // const check = () =>
    //     marks().forEach((mark) => {
    //       const rect = mark.getBoundingClientRect()
    //       if (rect.width === 0) return
    //       // The centre and four points around it: over a glyph's edge, what most of the mark covers.
    //       const votes = [
    //         [0.5, 0.5],
    //         [0.25, 0.25],
    //         [0.75, 0.25],
    //         [0.25, 0.75],
    //         [0.75, 0.75],
    //       ].map(([x, y]) => surfaceAt(mark, rect.left + rect.width * x, rect.top + rect.height * y))
    //       const dark = votes.filter((vote) => vote === "dark").length
    //       const light = votes.filter((vote) => vote === "light").length
    //       const surface = dark === light ? votes[0] : dark > light ? "dark" : "light"
    //       if (surface && mark.dataset.onSurface !== surface) mark.dataset.onSurface = surface
    //       if (!surface) delete mark.dataset.onSurface
    //     })
    //   const frame = { id: 0, timer: 0, again: false }
    //   const schedule = () => {
    //     if (frame.id) return
    //     frame.id = requestAnimationFrame(() => {
    //       frame.id = 0
    //       check()
    //     })
    //   }
    //   // The page changes under a still mark too: the theme, a page swapped in, the film starting, a
    //   // plate animating. Animations change it every frame, so at most one check per 400ms, and one
    //   // after the last change.
    //   const changed = () => {
    //     if (frame.timer) {
    //       frame.again = true
    //       return
    //     }
    //     schedule()
    //     frame.timer = window.setTimeout(() => {
    //       frame.timer = 0
    //       if (!frame.again) return
    //       frame.again = false
    //       changed()
    //     }, 400)
    //   }
    //   const mutations = new MutationObserver(
    //     (records) => records.some((record) => record.attributeName !== "data-on-surface") && changed(),
    //   )
    //   const scheme = window.matchMedia("(prefers-color-scheme: dark)")
    //   check()
    //   window.addEventListener("scroll", schedule, { passive: true })
    //   window.addEventListener("resize", schedule)
    //   scheme.addEventListener("change", schedule)
    //   document.addEventListener("transitionend", changed, true)
    //   document.addEventListener("animationend", changed, true)
    //   mutations.observe(document.documentElement, { subtree: true, childList: true, attributes: true })
    //   return () => {
    //     cancelAnimationFrame(frame.id)
    //     clearTimeout(frame.timer)
    //     mutations.disconnect()
    //     window.removeEventListener("scroll", schedule)
    //     window.removeEventListener("resize", schedule)
    //     scheme.removeEventListener("change", schedule)
    // // ... (truncated 21 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Keeps fixed marks (the GitHub mark, the product chevrons, the /font logo) readable over whatever scrolls under
 * them: each gets `data-on-surface="dark"` or `"light"` from what is behind its centre, and CSS
 * gives it that colour scheme, so its light-dark() colours switch to the matching artwork at once.
 * Behind it means the first element under the mark that says what it is: `data-surface` on it or an
 * ancestor (for media and canvases), else its own background colour (an SVG shape's fill) when
 * mostly opaque. Nothing
 * decisive (the page itself) leaves the attribute off, so the page theme decides. It checks again
 * when something could have changed behind a mark, and never while nothing does.
 */
 0–1 channels.
function channels(value: string) {
  const numbers = value.match(/[\d.]+/g)?.map(Number)
  if (!numbers || numbers.length < 3) return undefined
  const scale = value.startsWith("color(") ? 1 : 255
  return { r: numbers[0] / scale, g: numbers[1] / scale, b: numbers[2] / scale, alpha: numbers[3] ?? 1 }
}"#;
