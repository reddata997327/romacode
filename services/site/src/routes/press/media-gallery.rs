//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/press/media-gallery.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Marked } from "~/component/site/marked"
//   import { useI18n } from "~/context/i18n-context"
//   import "./media-gallery.css"
//   import { createEffect, createSignal, For, Match, on, onCleanup, onMount, Show, Switch } from "solid-js"
//   import { fanMotion } from "~/component/site/fan-motion"
//   import type { PressMediaItem } from "~/lib/press-content"
//   import { Still } from "~/component/site/media"
//   import { mediaUrl } from "~/lib/media"
//   import { inlineKey, scrollLeftFor, scrollStart } from "~/lib/direction"
//   import { staticRender } from "~/lib/static-render"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn MediaGallery(_props: String /* { products: Product[]; style: Style } */) {
    // const i18n = useI18n()
    //   const [open, setOpen] = createSignal<{ product: number; item: number; from: HTMLElement }>()
    //   const show = (product: number, item: number, event: MouseEvent) =>
    //     setOpen({ product, item, from: event.currentTarget as HTMLElement })
    //
    //   return (
    //     <div data-component="press-gallery" data-style={props.style}>
    //       <For each={props.products}>
    //         {(product, productIndex) => (
    //           <Show
    //             when={props.style !== "products"}
    //             fallback={
    //               // "products" (default): one column per product with its name and count, one
    //               // representative image (the product film's poster) that opens the lightbox on all of
    //               // the product's media, and one Download all button. No per-item actions.
    //               <section data-slot="group" aria-label={i18n.t("press.ui.media", { name: product.name })}>
    //                 <div data-slot="group-head">
    //                   <h3>{product.name}</h3>
    //                   <span data-slot="count">{i18n.t("press.ui.items", { count: product.items.length })}</span>
    //                 </div>
    //                 <Thumb item={product.items[0]} onClick={(event) => show(productIndex(), 0, event)} />
    //                 <a
    //                   href={product.zip.href}
    //                   download={`romacode-${product.slug}-media.zip`}
    //                   data-slot="product-download"
    //                   data-variant="neutral"
    //                   data-component="site-button"
    //                 >
    //                   <Marked text={i18n.t("press.ui.downloadAll", { name: product.name })} slots={{ sr: "sr-only" }} />
    //                   <span data-slot="size">{product.zip.size}</span>
    //                   <DownloadIcon />
    //                 </a>
    //                 {/* In a narrow column the size moves out of the button to a muted line under it. * /}
    //                 <span data-slot="zip-size" aria-hidden="true">
    //                   {i18n.t("press.ui.zipSize", { size: product.zip.size })}
    //                 </span>
    //               </section>
    //             }
    //           >
    //             <section data-slot="group" aria-label={i18n.t("press.ui.media", { name: product.name })}>
    //               <div data-slot="group-head">
    //                 <h3>{product.name}</h3>
    //                 <span data-slot="count">{i18n.t("press.ui.items", { count: product.items.length })}</span>
    //                 <a
    //                   href={product.zip.href}
    //                   download={`romacode-${product.slug}-media.zip`}
    //                   data-slot="group-download"
    //                   data-variant="neutral"
    //                   data-component="site-button"
    //                 >
    //                   <Marked text={i18n.t("press.ui.downloadAll", { name: product.name })} slots={{ sr: "sr-only" }} />
    //                   <span data-slot="size">{product.zip.size}</span>
    //                   <DownloadIcon />
    //                 </a>
    //               </div>
    //               <Switch>
    //                 <Match when={props.style === "strip"}>
    //                   <Strip product={product} onOpen={(item, event) => show(productIndex(), item, event)} />
    //                 </Match>
    //                 <Match when={props.style === "thumbnails"}>
    // // ... (truncated 59 lines)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightboxMedia {
    pub name: String,
    pub items: Vec<String /* Pick<PressMediaItem, "title" | "image" | "video" | "width" | "height"> */>,
}
pub fn Lightbox(_props______product__LightboxMedia___index__number___onIndex___index__number_____void___onClose________void__: String) {
    // const i18n = useI18n()
    //   let root!: HTMLDivElement
    //   const item = () => props.product.items[props.index]
    //   const count = () => props.product.items.length
    //   const step = (by: number) => props.onIndex((props.index + by + count()) % count())
    //   const file = (src: string) => src.split("/").pop() ?? src
    //
    //   const keys = (event: KeyboardEvent) => {
    //     if (event.key === "Escape") return props.onClose()
    //     if (inlineKey(event) === "ArrowRight") return step(1)
    //     if (inlineKey(event) === "ArrowLeft") return step(-1)
    //     if (event.key !== "Tab") return
    //     // Keep focus inside the lightbox.
    //     const focusable = [...root.querySelectorAll<HTMLElement>("button, a[href], video[controls]")]
    //     const first = focusable[0]
    //     const last = focusable.at(-1)
    //     if (event.shiftKey && document.activeElement === first) {
    //       event.preventDefault()
    //       last?.focus()
    //     }
    //     if (!event.shiftKey && document.activeElement === last) {
    //       event.preventDefault()
    //       first?.focus()
    //     }
    //   }
    //
    //   createEffect(() => {
    //     document.addEventListener("keydown", keys)
    //     const overflow = document.documentElement.style.overflow
    //     document.documentElement.style.overflow = "hidden"
    //     root.querySelector<HTMLElement>('[data-slot="close"]')?.focus()
    //     onCleanup(() => {
    //       document.removeEventListener("keydown", keys)
    //       document.documentElement.style.overflow = overflow
    //     })
    //   })
    //
    //   // Rendered in place (not in a portal) so the site's button styles still apply
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Product = {
  name: string
  slug: string
  zip: { href: string; size: string }
  items: PressMediaItem[]
}

type Style = "products" | "strip" | "thumbnails" | "filmstrip" | "grid" | "wall" | "fan"

/**
 * The press media, one group per product, in one of seven layouts (Settings › Press media layout).
 * Every layout opens the same lightbox: arrow keys move through the product's media, Escape closes,
 * focus stays inside, and each still or video downloads from there.
 */


// The thumbnails are drawn at most 385px wide: their copies (media.tsx) are 800px.
const thumbSizes = "385px"

/** A thumbnail button; videos carry a small play mark. */
function Thumb(props: { item: PressMediaItem; onClick: (event: MouseEvent) => void; current?: boolean }) {
  const i18n = useI18n()
  return (
    <button
      type="button"
      data-slot="thumb"
      data-kind={props.item.kind}
      aria-current={props.current ? "true" : undefined}
      onClick={(event) => props.onClick(event)}
    >
      <Still
        src={props.item.thumb}
        sizes={thumbSizes}
        alt=""
        width={props.item.width}
        height={props.item.height}
        loading="lazy"
        decoding="async"
      />
      <Show when={props.item.kind === "video"}>
        <span data-slot="play" aria-hidden="true">
          <PlayIcon />
        </span>
      </Show>
      <span data-slot="sr-only">
        {i18n.t(props.item.kind === "video" ? "press.ui.openVideo" : "press.ui.open", { title: props.item.title })}
      </span>
    </button>
  )
}

/** A thumbnail with its caption, then its downloads and a copy-link icon. */
function Tile(props: {
  item: PressMediaItem
  copied: boolean
  onOpen: (event: MouseEvent) => void
  onCopy: () => void
}) {
  const i18n = useI18n()
  const file = (src: string) => src.split("/").pop() ?? src
  return (
    <>
      <Thumb item={props.item} onClick={props.onOpen} />
      <div data-slot="tile-meta">
        <span data-slot="caption-text">{props.item.title}</span>
        <div data-slot="tile-actions">
          <a href={props.item.image} download={file(props.item.image)} data-slot="tile-action">
            <Marked
              text={i18n.t("press.ui.fileOf", { format: "JPG", title: props.item.title })}
              slots={{ sr: "sr-only" }}
            />
            <DownloadIcon />
          </a>
          <Show when={props.item.video}>
            {(video) => (
              <a href={video()} download={file(video())} data-slot="tile-action">
                <Marked
                  text={i18n.t("press.ui.fileOf", { format: "MP4", title: props.item.title })}
                  slots={{ sr: "sr-only" }}
                />
                <DownloadIcon />
              </a>
            )}
          </Show>
          <button
            type="button"
            data-slot="tile-action"
            data-tip={i18n.t("changelog.share.copy")}
            data-tip-align="center"
            aria-label={i18n.t("press.ui.copyLinkTo", { title: props.item.title })}
            onClick={props.onCopy}
          >
            <Show when={props.copied} fallback={<CopyIcon />}>
              <CheckIcon />
            </Show>
          </button>
        </div>
      </div>
    </>
  )
}

/** Copies an item's absolute link and marks it as copied for a moment. */
function useCopyLink() {
  const [copied, setCopied] = createSignal<string>()
  const copy = (item: PressMediaItem) => {
    void navigator.clipboard.writeText(new URL(item.video ?? item.image, location.href).href)
    setCopied(item.id)
    setTimeout(() => setCopied((current) => (current === item.id ? undefined : current)), 1500)
  }
  return { copied, copy }
}

/**
 * "strip" (default): one row of small thumbnails per product, no big image. It scrolls sideways
 * (swipe, trackpad, the arrow buttons, or ←/→ between thumbnails) and snaps to each thumbnail; the
 * edges fade where there is more to scroll. A thumbnail opens the lightbox.
 */
function Strip(props: { product: Product; onOpen: (item: number, event: MouseEvent) => void }) {
  const i18n = useI18n()
  const link = useCopyLink()
  const [edges, setEdges] = createSignal({ start: true, end: false })
  let track!: HTMLUListElement
  const measure = () =>
    setEdges({
      start: scrollStart(track) <= 1,
      end: scrollStart(track) + track.clientWidth >= track.scrollWidth - 1,
    })
  onMount(() => {
    measure()
    const observer = new ResizeObserver(measure)
    observer.observe(track)
    onCleanup(() => observer.disconnect())
  })
  const page = (direction: 1 | -1) =>
    track.scrollBy({ left: scrollLeftFor(track, direction * track.clientWidth * 0.8), behavior: "smooth" })
  // ←/→ move focus between thumbnails, scrolling the next one into view.
  const keys = (event: KeyboardEvent) => {
    const key = inlineKey(event)
    if (key !== "ArrowRight" && key !== "ArrowLeft") return
    const thumbs = [...track.querySelectorAll<HTMLElement>('[data-slot="thumb"]')]
    const index = thumbs.indexOf(document.activeElement as HTMLElement)
    if (index < 0) return
    event.preventDefault()
    const next = thumbs[Math.min(thumbs.length - 1, Math.max(0, index + (key === "ArrowRight" ? 1 : -1)))]
    next.focus({ preventScroll: true })
    next.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" })
  }
  return (
    <div
      data-slot="strip-carousel"
      data-at-start={edges().start ? "" : undefined}
      data-at-end={edges().end ? "" : undefined}
    >
      <ul ref={track} data-slot="strip-track" onScroll={measure} onKeyDown={keys}>
        <For each={props.product.items}>
          {(item, index) => (
            <li>
              <Tile
                item={item}
                copied={link.copied() === item.id}
                onOpen={(event) => props.onOpen(index(), event)}
                onCopy={() => link.copy(item)}
              />
            </li>
          )}
        </For>
      </ul>
      <button
        type="button"
       "#;
