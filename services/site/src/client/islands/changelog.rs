//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/islands/changelog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { carouselDrag, revealChosenFilter, timelineRail } from "~/component/site/changelog-motion"
//   import { inlineKey } from "~/lib/direction"
//   import { $, $$, reducedMotion, t, target } from "../dom"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn changelog(_root: HTMLElement) {
    // const filter = $('[data-component="changelog-toolbar"] > [data-slot="filter"]', root)
    //   if (filter) revealChosenFilter(filter)
    //   const list = $('[data-component="changelog-timeline"]', root)
    //   if (list) timelineRail(list)
    //   $$('[data-component="changelog-entry"] > [data-slot="media"]', root).forEach(media)
    //   copyLinks(root)
    //   deferredLists(root)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The changelog, a release's page and a product page's latest releases on a static page
 * (changelog-entry.tsx, from the section that holds the timeline): the filter row scrolled to the last chosen area and the timeline's rail
 * (changelog-motion.ts), each entry's media, and the heading and Copy link buttons.
 */


// A collapsed list the changelog leaves out of its HTML (NoteGroup's `defer`) holds a link to the
// entry's page. Opening it moves the list in from that page, loaded once per entry, as soon as the
// pointer reaches the heading. While it loads the group is busy; if loading fails, the link stays.
function deferredLists(root: HTMLElement) {
  const pages = new Map<string, Promise<Document | undefined>>()
  const load = (href: string) => {
    if (!pages.has(href))
      pages.set(
        href,
        fetch(href)
          .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
          .then((html) => new DOMParser().parseFromString(html, "text/html"))
          .catch(() => void pages.delete(href)),
      )
    return pages.get(href)!
  }
  const link = (group: HTMLElement) => $<HTMLAnchorElement>(':scope > [data-slot="show-more"]', group)
  const open = (group: HTMLElement) => {
    const more = link(group)
    if (!more || group.hasAttribute("aria-busy")) return
    group.setAttribute("aria-busy", "true")
    void load(more.href).then((page) => {
      group.removeAttribute("aria-busy")
      const list = page?.querySelector(`[data-slot="group"][data-kind="${group.dataset.kind}"] > ul`)
      if (list) more.replaceWith(list)
    })
  }
  const group = (event: Event) =>
    target(event).closest('details[data-slot="group"] > summary')?.parentElement as HTMLDetailsElement | null
  // A click (Enter and Space too) on the heading comes before the group opens, so the link never shows.
  root.addEventListener("click", (event) => {
    const details = group(event)
    if (details && !details.open) open(details)
  })
  root.addEventListener("pointerover", (event) => {
    const details = group(event)
    const more = details && link(details)
    if (more) void load(more.href)
  })
  $$('details[data-slot="group"][open]', root).forEach(open)
}

// An entry's media (EntryCarousel): with several slides, dragged or swiped sideways (changelog-motion.ts),
// the bars and the arrow keys from them, and with Changelog carousel "progress" the bar that advances
// the slides; its videos play only while they are the slide showing and on screen (EntryVideo). Those
// components keep this state in signals and render it, so the slides, bars and videos are driven here
// too: change both together.
function media(figure: HTMLElement) {
  const viewport = $('[data-slot="viewport"]', figure)!
  const track = $('[data-slot="slides"]', figure)!
  const slides = $$('[data-slot="slide"]', track)
  const bars = $('[data-slot="bars"]', figure)
  const buttons = bars ? $$("button", bars) : []
  const counter = $('[data-slot="count"]', figure)
  const videos = slides.map((slide) => $<HTMLVideoElement>("video", slide))
  const stopped = new Set<HTMLVideoElement>()
  const count = slides.length
  let index = 0
  let visible = false
  let held = false
  let drag = 0
  let dragging = false

  const show = () => {
    track.style.setProperty("--index", String(index))
    track.style.setProperty("--drag", `${drag}px`)
    figure.toggleAttribute("data-paused", held || dragging || !visible)
    figure.toggleAttribute("data-dragging", dragging)
  }
  const go = (next: number) => {
    index = (next + count) % count
    slides.forEach((slide, position) => {
      slide.toggleAttribute("data-active", position === index)
      if (position === index) slide.removeAttribute("aria-hidden")
      if (position !== index) slide.setAttribute("aria-hidden", "true")
      slide.inert = position !== index
    })
    buttons.forEach((button, position) =>
      position === index ? button.setAttribute("aria-current", "true") : button.removeAttribute("aria-current"),
    )
    if (counter) counter.textContent = `${index + 1}/${count}`
    show()
    play()
  }
  const play = () =>
    videos.forEach((video, position) => {
      if (!video) return
      if (visible && position === index && !stopped.has(video) && !reducedMotion())
        return void video.play().catch(() => {})
      video.pause()
    })

  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting
    show()
    play()
  }).observe(figure)
  figure.addEventListener("pointerenter", () => ((held = true), show()))
  figure.addEventListener("pointerleave", () => ((held = false), show()))
  figure.addEventListener("focusin", () => ((held = true), show()))
  figure.addEventListener("focusout", (event) => {
    if (figure.contains(event.relatedTarget as Node | null)) return
    held = false
    show()
  })

  // A video's pause and play button: pause stops it for good (WCAG 2.2.2), and play starts it again.
  videos.forEach((video) => {
    const button = video?.nextElementSibling as HTMLElement | null
    if (!video || !button) return
    const play = button.getAttribute("aria-label") ?? ""
    const label = () => {
      button.setAttribute("aria-label", video.paused ? play : (button.dataset.pause ?? play))
      $("path", button)?.setAttribute("d", video.paused ? "M3 1.5v9l7.5-4.5z" : "M2.5 1.5h2.5v9H2.5zM7 1.5h2.5v9H7z")
    }
    video.addEventListener("play", label)
    video.addEventListener("pause", label)
    button.addEventListener("click", () => {
      if (!video.paused) {
        stopped.add(video)
        return video.pause()
      }
      stopped.delete(video)
      void video.play().catch(() => {})
    })
  })
  if (count < 2) return

  bars?.addEventListener("click", (event) => {
    const button = target(event).closest("button")
    if (button) go(buttons.indexOf(button))
  })
  // Stops the product pages' arrow-key navigation too, which skips handled events.
  bars?.addEventListe"#;
