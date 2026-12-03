//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/sheet-motion.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SheetControl {
    pub open: String /* (trigger: HTMLElement) => void */,
    pub close: String /* () => void */,
}
pub fn sheetMotion(_root: HTMLElement) {
    // const slot = (name: string) => root.querySelector<HTMLElement>(`[data-slot="${name}"]`)!
    //   const panel = slot("panel")
    //   const backdrop = slot("backdrop")
    //   const head = slot("head")
    //   const body = slot("body")
    //   let y = 0
    //   let height = 0
    //   let open = false
    //   let returnTo: HTMLElement | undefined
    //   let stop: (() => void) | undefined
    //   let drag: { start: number
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A bottom sheet's behaviour, on the markup sheet.tsx renders: a drag handle over the content, a
 * medium and a large detent, and dismissal by dragging or flicking down, a backdrop tap or Escape.
 * Focus moves into it (to the current row, else the first) and back to the trigger on close. No Solid
 * here, so the pages that never hydrate (src/client) drive the same sheet, and only touch devices,
 * which get sheets, load it.
 */
// The medium detent shows this share of the viewport; dragging up or a long list reaches the large one.
const MEDIUM = 0.6

/** Starts a sheet (`[data-component="sheet"]`). */
 from: number; moved: boolean } | undefined
  const samples: { t: number; p: number }[] = []

  const reduced = () => matchMedia("(prefers-reduced-motion: reduce)").matches
  const medium = () => Math.max(0, height - window.innerHeight * MEDIUM)
  const snaps = () => (medium() > 8 ? [0, medium()] : [0])

  const setY = (next: number) => {
    y = next
    panel.style.transform = `translate3d(0, ${next}px, 0)`
    const start = medium()
    backdrop.style.opacity = String(Math.min(1, Math.max(0, 1 - (next - start) / Math.max(1, height - start))))
  }

  const animate = (
    to: number,
    options: { velocity?: number; damping: number; response: number; done?: () => void },
  ) => {
    stop?.()
    if (reduced()) {
      setY(to)
      options.done?.()
      return
    }
    stop = spring(y, to, options.velocity ?? 0, options.damping, options.response, setY, options.done)
  }

  const show = (trigger: HTMLElement) => {
    if (open) return
    open = true
    returnTo = trigger
    trigger.setAttribute("aria-expanded", "true")
    if (!root.matches(":popover-open")) root.showPopover()
    height = panel.offsetHeight
    // Open at the medium detent with the current row in view; when the body can't scroll it into
    // view there (it is near the end), open at the large detent instead.
    const current = body.querySelector<HTMLElement>('[aria-current="true"]')
    const reveal = (at: number) => {
      if (!current) return true
      const top = window.innerHeight - height + at + head.offsetHeight
      body.scrollTop = Math.max(0, current.offsetTop - (window.innerHeight - top - current.offsetHeight) / 2)
      return top + current.offsetTop - body.scrollTop + current.offsetHeight <= window.innerHeight
    }
    body.scrollTop = 0
    const start = reveal(medium()) ? medium() : 0
    if (start === 0) reveal(0)
    if (reduced()) {
      setY(start)
      root.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 200, easing: "ease" })
    } else {
      setY(height)
      animate(start, { damping: 1, response: 0.38 })
    }
    ;(current ?? body.querySelector<HTMLElement>("a[href], button"))?.focus({ preventScroll: true })
  }

  const hide = (velocity = 0) => {
    if (!open) return
    open = false
    returnTo?.setAttribute("aria-expanded", "false")
    returnTo?.focus({ preventScroll: true })
    const done = () => {
      if (open) return
      if (root.matches(":popover-open")) root.hidePopover()
      panel.style.removeProperty("transform")
      backdrop.style.removeProperty("opacity")
    }
    if (reduced()) {
      stop?.()
      root.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 160, easing: "ease" }).finished.then(done)
      return
    }
    animate(height, { velocity, damping: 1, response: 0.28, done })
  }

  const toggleDetent = () => {
    const s = snaps()
    animate(Math.abs(y - Math.min(...s)) < 2 ? Math.max(...s) : Math.min(...s), { damping: 1, response: 0.35 })
  }

  const startDrag = (p: number) => {
    stop?.()
    height = panel.offsetHeight
    drag = { start: p, from: y, moved: false }
    samples.length = 0
    samples.push({ t: performance.now(), p })
  }

  const moveDrag = (p: number) => {
    if (!drag) return
    if (Math.abs(p - drag.start) > 4) drag.moved = true
    const next = drag.from + p - drag.start
    // Past the large detent the sheet follows less and less: a soft edge instead of a wall.
    setY(next < 0 ? -rubberband(-next, height) : next)
    const t = performance.now()
    samples.push({ t, p })
    while (samples.length > 2 && t - samples[0].t > 90) samples.shift()
  }

  const endDrag = () => {
    if (!drag) return
    drag = undefined
    const first = samples[0]
    const last = samples[samples.length - 1]
    const velocity = last.t > first.t ? ((last.p - first.p) / (last.t - first.t)) * 1000 : 0
    // A flick goes to the next detent (or closed) in its direction. A slower release goes to the
    // detent nearest to where its momentum would carry it.
    const options = [...snaps(), height]
    const projected = y + ((velocity / 1000) * 0.99) / (1 - 0.99)
    const target =
      velocity > 500
        ? (options.find((option) => option > y + 1) ?? height)
        : velocity < -500
          ? (options.findLast((option) => option < y - 1) ?? 0)
          : options.reduce((a, b) => (Math.abs(b - projected) < Math.abs(a - projected) ? b : a))
    if (target === height) return hide(velocity)
    animate(target, { velocity, damping: 0.86, response: 0.32 })
  }

  // Opened or closed by the browser itself (popovertarget before the code loaded).
  const toggle = (event: Event) => {
    if (!(event instanceof ToggleEvent)) return
    if (event.newState === "open" && !open) {
      open = true
      height = panel.offsetHeight
      setY(medium())
    }
    if (event.newState === "closed") open = false
  }

  const keydown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      // Stops here, so the site's own Escape doesn't also close the phone menu behind.
      event.preventDefault()
      event.stopPropagation()
      hide()
    }
    if (event.key === "Tab") trapFocus(root, event)
  }

  const headDown = (event: PointerEvent) => {
    if (!event.isPrimary || drag) return
    head.setPointerCapture(event.pointerId)
    startDrag(event.clientY)
    const move = (e: PointerEvent) => moveDrag(e.clientY)
    co"#;
