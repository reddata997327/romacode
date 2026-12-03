//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/products.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Marked } from "./marked"
//   import "./products.css"
//   import {
//   import { useNavigate, type Navigator } from "@solidjs/router"
//   import { Link } from "@solidjs/meta"
//   import { useI18n } from "~/context/i18n"
//   import { useLanguage } from "~/context/language"
//   import { useArea } from "~/i18n/content"
//   import { extensionCardSource, productsSource } from "~/i18n/content/areas/products"
//   import type { DownloadPlatform } from "~/routes/download/types"
//   import {
//   import { strip } from "~/lib/language"
//   import { copyOnClick, copySelection } from "~/lib/clipboard"
//   import { detectPlatform, isMobile, requestPlatform } from "~/lib/platform"
//   import { Chevron, NewTab, PlatformIcon } from "./icons"
//   import { onCloseMenus } from "./menu-open"
//   import { placeMenu } from "./place-menu"
//   import { Sheet, prefersSheet, type SheetControl } from "./sheet"
//   import { holdPopstate } from "./popstate"
//   import {
//   import { designCopy, designMode } from "./design-copy"
//   import { sortableProducts } from "./products-order"
//   import { carouselBreakpoints, cardEasingCurves, siteSettings } from "./settings"
//   import { pageMedia, productVideo } from "./videos"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn useCardShrink(_slug: String /* () => PageSlug */) {
    // const navigate = useNavigate()
    //   onMount(() => {
    //     const enabled = () => siteSettings.cardTransition === "grow" && !!document.startViewTransition
    //     // The router swaps the page as soon as popstate fires, too early for the transition's first
    //     // snapshot. Hold the event back and hand the router a copy once that snapshot is taken.
    //     let replaying = false
    //     const release = holdPopstate(() => {
    //       const page = cardPage(strip(window.location.pathname))
    //       if (replaying || !enabled() || !page) return false
    //       shrink(slug(), page, pageScroll[page].get(history.state?._depth), () => {
    //         replaying = true
    //         window.dispatchEvent(new PopStateEvent("popstate", { state: history.state }))
    //         replaying = false
    //       })
    //       return true
    //     })
    //     const click = (event: MouseEvent) => {
    //       if (event.defaultPrevented || event.button !== 0 || !enabled()) return
    //       if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
    //       const anchor = (event.target as Element).closest("a[href]")
    //       if (!(anchor instanceof HTMLAnchorElement) || anchor.target) return
    //       const url = new URL(anchor.href)
    //       const page = cardPage(strip(url.pathname))
    //       if (url.origin !== window.location.origin || !page || url.search || url.hash) return
    //       event.preventDefault()
    //       shrink(slug(), page, lastScroll[page], () => navigate(url.pathname, { scroll: false }))
    //     }
    //     document.addEventListener("click", click, true)
    //     onCleanup(() => {
    //       release()
    //       document.removeEventListener("click", click, true)
    //     })
    //   })
    // }
    //
    // function shrink(slug: PageSlug, page: CardPage, saved: Scroll | undefined, go: () => void) {
    //   // The hero carries the transition name through the same rule as the forward grow. With reduced
    //   // motion, or with the hero scrolled mostly out of view (it would fly in from off screen), nothing
    //   // moves: the pages only crossfade.
    //   const hero = document.querySelector('[data-component="product-hero"]')?.getBoundingClientRect()
    //   const morph = !prefersReducedMotion() && !!hero && onScreen(hero)
    //   markCard(morph ? "shrink" : "fade", cardTiming())
    //   const media = pageMedia(siteSettings.productVideos, slug, "portrait", document.documentElement.dataset.locale)
    //   const poster = media?.still ?? media?.poster
    //   let card: HTMLElement | undefined
    //   // As in the grow: the page changes exactly once, inside the transition or after 400ms.
    //   let gone = false
    //   const leave = () => {
    //     if (gone) return
    //     gone = true
    //     go()
    //   }
    //   const transition = document.startViewTransition(async () => {
    //     clearTimeout(fallback)
    //     leave()
    //     const [found] = await Promise.all([
    //       elementReady(
    //         `[data-component="products"][data-layout="${page === "/" ? "carousel" : "grid"}"] [data-slot="media"][data-product="${slug}"]`,
    //       ),
    //       poster ? imageReady(poster, stillSizes.card) : undefined,
    // // ... (truncated 370 lines)
}
pub fn ProductCarouselSkeleton() {
    // const productCopy = useArea("products", productsSource)
    //   return (
    //     <div data-component="products-skeleton" data-phone-content={siteSettings.phoneCardContent} aria-hidden="true">
    //       <div data-slot="track">
    //         <For each={deviceOrder(products)}>
    //           {(product) => (
    //             <div data-component="product-card">
    //               <div data-slot="media" />
    //               <h3>
    //                 <span>{productCopy()[product.slug].name}</span>
    //               </h3>
    //               <p>
    //                 <span>{designCopy(`card.${product.slug}.body`, productCopy()[product.slug].body)}</span>
    //               </p>
    //               <span data-slot="button" />
    //             </div>
    //           )}
    //         </For>
    //       </div>
    //     </div>
    //   )
}
// (translation of export `ProductCarousel` fell back to source preservation: ';')
pub const PRODUCTCAROUSEL_ORIGINAL: &str = r#"export function ProductCarousel(props: {
  exclude?: ProductSlug
  header?: JSX.Element
  /** Under the cards, for the track `products-track`: the home page's previous and next (products-arrows.tsx). */
  arrows?: JSX.Element
}) {
  const i18n = useI18n()
  const language = useLanguage()
  const extensionCardCopy = useArea("extensionCard", extensionCardSource)
  const productCopy = useArea("products", productsSource)
  const navigate = useNavigate()
  let track: HTMLDivElement | undefined

  onMount(() => trackScroll("/", track))

  // The visitor's order (Mobile first on a phone or tablet), fixed at the first render.
  const order = deviceOrder(products)

  // The resting frames of the cards on the first screen: the first two on every width (a phone shows
  // the second's edge), the third and fourth where the carousel has room for them.
  const firstStills = () =>
    order.slice(0, 4).flatMap((product, index) => {
      const media = productVideo(siteSettings.productVideos, product.slug, "portrait", language.locale())
      const href = media?.still ?? media?.poster
      return href
        ? [
            {
              ...imageSources(href),
              media: [undefined, undefined, "(min-width: 640px)", "(min-width: 960px)"][index],
            },
          ]
        : []
    })

  return (
    <section
      data-component="products"
      data-section="products"
      data-layout="carousel"
      data-design="buttonHover cardTone cardInfo phoneCardContent cardVideo cardHover cardHoverEntry productBadges mobileCover mobileOrbShade cardLoopSpeed cardVideoCut cardTransition cardGrowDuration cardShrinkDuration cardEasing extensionsCard"
      data-tone={siteSettings.cardTone}
      data-card-info={siteSettings.cardInfo}
      data-phone-content={siteSettings.phoneCardContent}
      aria-label={i18n.t("site.products.label")}
    >
      {/* The home page writes carouselCss() ahead of its hero, which the cards' width sizes too. */}
      {/* On the home page t"#;
pub fn ProductGrid() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const productCopy = useArea("products", productsSource)
    //   const navigate = useNavigate()
    //   onMount(() => trackScroll("/product"))
    //
    //   return (
    //     <section
    //       data-component="products"
    //       data-section="products"
    //       data-layout="grid"
    //       data-design="buttonHover productButton cardTone cardInfo cardVideo cardHover cardHoverEntry productBadges mobileCover mobileOrbShade cardLoopSpeed cardVideoCut cardTransition cardGrowDuration cardShrinkDuration cardEasing"
    //       data-tone={siteSettings.cardTone}
    //       data-card-info={siteSettings.cardInfo}
    //       aria-label={i18n.t("site.products.gridLabel")}
    //     >
    //       <style>{carouselCss()}</style>
    //       {/* The cards' titles are h3s
}
pub fn carouselCss() {
    // return carouselBreakpoints
    //     .map((breakpoint) => {
    //       const visible = siteSettings.carousel[breakpoint.key]
    //       // Home sections span two cards ("3 columns") or run to the right edge ("4 columns").
    //       const bodyCards = siteSettings.sectionWidth[breakpoint.key] === "3 columns" ? 2 : 99
    //       const rule = `[data-site][data-page] [data-component="content"] { --visible: ${visible}; --gaps: ${Math.ceil(visible) - 1}; --body-cards: ${bodyCards}; }`
    //       return breakpoint.min === 0 ? rule : `@media (min-width: ${breakpoint.min}px) { ${rule} }`
    //     })
    //     .reverse()
    //     .join("\n")
}
// Original TypeScript signature (returns hovering stops the loop and switches to
  // it with a cut or a 320ms crossfade, and leaving switches back to the loop where it stopped.
  demo?: boolean
  /** The home page's first two cards (on every width): their stills are the largest paints above the fold. */
  priority?: boolean
})).
pub fn CardVideo(_props______src__string___poster__string___still___string___loop___string___set___boolean______The_video_s_first_frame_has_the_loop_s_framing__so_the_swap_is_a_short_crossfade__not_a_300ms_fade____matchesLoop___boolean______The_video_is_the_product_demo__Card_hover_entry___demo___hovering_stops_the_loop_and_switches_to______it_with_a_cut_or_a_320ms_crossfade__and_leaving_switches_back_to_the_loop_where_it_stopped____demo___boolean_______The_home_page_s_first_two_cards__on_every_width___their_stills_are_the_largest_paints_above_the_fold_______priority___boolean________const__still__setStill____createSignal_true_______The_product_video__megabytes__buffers_only_once_its_card_is_pointed_at_or_focused__or__on_phones_______once_the_sizzle_is_due_: String, _so_no_clip_competes_with_the_page_s_load____const__seen__setSeen____createSignal_false_______The_still_fades_in_over_the_black_card_once_it_has_loaded: String, _instead_of_popping_in____const__loaded__setLoaded____createSignal_false_______Phones_and_tablets__the_card_plays_its_hover_video: String, _the_sizzle_reel: String, _by_itself__card_video_ts_____const__sizzle__setSizzle____createSignal_false_______On_those: String, _the_sizzle_loads_its_metadata_once_the_card_is_near_and_the_rest_once_it_is_in_view____const__near__setNear____createSignal_false____let_video__HTMLVideoElement___undefined___let_idle__HTMLVideoElement___undefined___let_poster__HTMLImageElement___undefined____const_mode_________siteSettings_cardVideo___const_matching_________Boolean_props_matchesLoop_____siteSettings_cardHover______match____const_loopMode_______________if__sizzle____return__sizzle______if__props_demo__return_siteSettings_cardHover______cut_____cut_____demo______return_matching______match____siteSettings_cardHover______match_____crossfade____siteSettings_cardHover________onMount_____________rescueMedia_video______rescueMedia_idle______if__poster__complete____poster_naturalWidth___0__poster_setAttribute__data_loaded___________const_media___video__closest_HTMLElement____data_slot__media_________if___media__return________Again_whenever_Settings_changes_how_it_plays__Design_mode___from_the_still______createEffect_______________setStill_true________onCleanup__________cardVideo____________media__________________________mode__mode________________hover__siteSettings_cardHover______________loopSpeed__siteSettings_cardLoopSpeed______________demo__props_demo______________matchesLoop__props_matchesLoop______________still____props_still______________mobile__isMobile_detectPlatform__________________________________________still__setStill______________preload___level______level______auto____setSeen_true____setNear_true________________sizzle________setSizzle_true_______________loaded________setLoaded_true__________________________________________________return_________________video_________ref__video__________aria_hidden__true_____________The_demo_s_poster_is_its_first_product_frame__and_the_loop_covers_the_demo_until_a_frame____________of_it_is_on_screen__enter_waits_for_one___so_only_autoplay__which_takes_the_loop_away____________once_mounted__ever_shows_it_____________On_phones_the_cover_stays_over_it_until_a_frame_of_it_is_playing__so_it_needs_no_poster_____________A_clip_whose_still_is_its_own_poster__the_feature_clips__has_the_image_over_it_until_it____________plays__except_with_autoplay___so_the_attribute_would_only_download_it_again_as_WebP__________poster______________props_demo_____still______mode________autoplay_________________sizzle__________________props_loop_____props_still____mode________autoplay_________________undefined_______________posterFile_props_poster____________________data_set__props_set________undefined_____________For_the_static_pages__script__card_video_ts___________data_demo__props_demo________undefined__________data_matches_loop__props_matchesLoop________undefined__________muted_________loop_________playsinline_________preload__seen______auto____near______metadata_____none____________________VideoSources_src__props_src__video________video_____________video_________Show_________when__props_loop__________fallback______________Still_____________data_slot__still______________src__props_still____props_poster______________sizes__props_still___stillSizes_card___stillSizes_clip_________________The_product_pages__feature_clips__the_only_cards_without_a_loop__are_1600___1000______________width__1600______________height__1000______________alt________________data_set__props_set________undefined______________data_mode__props_still____crossfade____mode________________data_hidden__still_____undefined___________________data_loaded__loaded__________undefined___________________________________________loop____________________________________The_loop_s_first_frame_as_an_image__shown_as_soon_as_it_loads__Site_s_pre_paint_________________script_marks_it__before_the_page_s_code_runs___the_loop_then_fades_in_over_it__Its_________________data_loaded_is_set_directly__so_hydration_never_takes_it_away_again___________________Still_______________ref__poster________________data_slot__still________________data_poster_______________src__props_still____props_poster________________sizes__stillSizes_card________________width__1064________________height__1330________________alt__________________aria_hidden__true________________fetchpriority__props_priority____high____undefined___________________Cards_off_the_first_screen_stay_grey_until_they_are_scrolled_near________________loading__props_priority___undefined____lazy_________________data_set__props_set________undefined________________data_mode__loopMode__________________data_hidden__still_____undefined_____________________onLoad___event_____event_currentTarget_setAttribute__data_loaded____________________________________video_______________ref__idle________________data_slot__still___________________No_poster__the_still_image_under_it_is_the_same_frame__and_the_loop_stays_hidden___________________data_loaded__until_it_has_one_of_its_own__so_a_poster_would_only_be_a_second_download________________data_set__props_set________undefined________________data_mode__loopMode__________________data_hidden__still_____undefined_____________________data_loaded__loaded__________undefined________________aria_hidden__true________________muted_______________loop_______________playsinline__________________Nothing_loads_until_the_loop_first_plays__rest___after_the_page_has_loaded________________preload__none_______________________________VideoSources_src__loop____video________idle___________________video___________________________________Show_________: String) {
    // const [platform, setPlatform] = createSignal(requestPlatform())
    //   onMount(() => setPlatform(detectPlatform()))
    //   return platform
}
pub fn useDevicePlatform() {
    // const [platform, setPlatform] = createSignal(requestPlatform())
    //   onMount(() => setPlatform(detectPlatform()))
    //   return platform
}
pub fn ProductAction(_props: String /* { slug: PageSlug; split?: boolean; both?: boolean } */) {
    // const language = useLanguage()
    //   const i18n = useI18n()
    //   const extensionCardCopy = useArea("extensionCard", extensionCardSource)
    //   const productCopy = useArea("products", productsSource)
    //   // The server and hydration read the same platform (requestPlatform), so the button renders
    //   // "Download for macOS" at its final width instead of growing after load.
    //   const platform = useDevicePlatform()
    //   const mobile = () => isMobile(platform())
    //   const [os, setOS] = createSignal<OS>(requestOS())
    //   // The build for this computer, once the browser has said (the Mac's chip, Windows or Linux on ARM64; detectDesktopDownload).
    //   const [build, setBuild] = createSignal<DownloadPlatform>()
    //   const [open, setOpen] = createSignal(false)
    //   onCloseMenus(() => setOpen(false))
    //   const [copied, setCopied] = createSignal<string>()
    //   // Touch phones and tablets get the menu as a bottom sheet (sheet.tsx); pointers keep the dropdown.
    //   const [sheet, setSheet] = createSignal(false)
    //   const menuID = createUniqueId()
    //   let menu: HTMLDivElement | undefined
    //   let trigger: HTMLButtonElement | undefined
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   let sheetControl: SheetControl | undefined
    //
    //   // A store's listing, or a page of this site (localized) until the app is listed.
    //   const stores = mobileStores.map((store) => ({
    //     ...store,
    //     href: store.href.startsWith("/") ? language.route(store.href) : store.href,
    //   }))
    //   // A store still coming soon is never a device's own button: Android gets the iPhone-first layout.
    //   const store = () => stores.find((item) => !item.soon && item.platform.toLowerCase() === platform())
    //   // While Android is coming soon, everyone but an iPhone gets the iPhone app's button, with a menu
    //   // (or both buttons) listing Android as coming soon.
    //   const iosFirst = () => androidSoon && props.slug === "mobile" && !store()
    //   const ios = stores.find((item) => item.platform === "iOS")!
    //
    //   // While its menu is open, the card (carousel, /product) keeps its hover state and its buttons:
    //   // the pointer moving from the card into the menu doesn't end it (CardVideo, products.css).
    //   createEffect(
    //     on(open, (isOpen, wasOpen) => {
    //       const card = menu?.closest<HTMLElement>('[data-component="product-card"]')
    //       if (!card) return
    //       card.toggleAttribute("data-menu-open", isOpen)
    //       if (wasOpen && !isOpen) card.dispatchEvent(new Event("menuclose"))
    //     }),
    //   )
    //   onCleanup(() => menu?.closest('[data-component="product-card"]')?.removeAttribute("data-menu-open"))
    //
    //   onMount(() => {
    //     setOS(detectOS())
    //     setSheet(prefersSheet())
    //     if (props.slug === "desktop") void detectDesktopDownload().then(setBuild)
    //     onCleanup(() => clearTimeout(timer))
    //   })
    //   // While the menu is open, Escape or a click outside it closes it.
    //   createEffect(() => {
    //     if (!open()) return
    //     const close = (event: Event) => {
    //       if (event instanceof KeyboardEvent && event.key !== "Escape") return
    //       if (event instanceof MouseEvent && menu?.contains(event.target as Node)) return
    //       if (event instanceof KeyboardEvent && menu?.contains(document.activeElement)) trigger?.focus()
    //       setOpen(false)
    // // ... (truncated 41 lines)
}
pub fn InstallTabs() {
    // const i18n = useI18n()
    //   const id = createUniqueId()
    //   const [selected, setSelected] = createSignal(0)
    //   const [copied, setCopied] = createSignal(false)
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   onCleanup(() => clearTimeout(timer))
    //
    //   const select = (index: number) => {
    //     clearTimeout(timer)
    //     setCopied(false)
    //     setSelected(index)
    //   }
    //
    //   const keyDown = (event: KeyboardEvent, index: number) => {
    //     const next = {
    //       ArrowLeft: (index - 1 + installs.length) % installs.length,
    //       ArrowRight: (index + 1) % installs.length,
    //       Home: 0,
    //       End: installs.length - 1,
    //     }[inlineKey(event)]
    //     if (next === undefined) return
    //     event.preventDefault()
    //     select(next)
    //     document.getElementById(`${id}-tab-${next}`)?.focus()
    //   }
    //
    //   const copy = () => {
    //     void navigator.clipboard.writeText(installs[selected()].command).then(() => {
    //       clearTimeout(timer)
    //       setCopied(true)
    //       timer = setTimeout(() => setCopied(false), 1500)
    //     })
    //   }
    //
    //   return (
    //     <div data-component="install-tabs">
    //       <div data-slot="tabs" role="tablist" aria-label={i18n.t("site.action.installMethod")}>
    //         <For each={installs}>
    //           {(item, index) => (
    //             <button
    //               type="button"
    //               role="tab"
    //               id={`${id}-tab-${index()}`}
    //               aria-controls={`${id}-panel`}
    //               aria-selected={selected() === index() ? "true" : "false"}
    //               tabIndex={selected() === index() ? 0 : -1}
    //               data-funnel={`install-tab:${item.id}`}
    //               onClick={() => select(index())}
    //               onKeyDown={(event) => keyDown(event, index())}
    //             >
    //               {item.id}
    //             </button>
    //           )}
    //         </For>
    //       </div>
    //       <div
    //         data-slot="code"
    //         id={`${id}-panel`}
    //         role="tabpanel"
    //         aria-labelledby={`${id}-tab-${selected()}`}
    // // ... (truncated 14 lines)
}
// Original TypeScript signature (returns CardTiming).
pub fn cardTiming() {
    // return {
    //     grow: siteSettings.cardGrowDuration,
    //     shrink: siteSettings.cardShrinkDuration,
    //     easing: cardEasingCurves[siteSettings.cardEasing],
    //     pageFade: siteSettings.cardPageFade,
    //     pageDelay: siteSettings.cardPageDelay,
    //     imageFade: siteSettings.cardImageFade,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Scroll = { y: number; x: number }
/** The pages a product page's hero can shrink back into a card on: the home carousel and the /product grid. */
type CardPage = "/" | "/product"

// Where each card page (and the home carousel) was scrolled, by the router's history depth, and
// the latest of them for links back to it (which open a new history entry).
const pageScroll = { "/": new Map<number | undefined, Scroll>(), "/product": new Map<number | undefined, Scroll>() }
const lastScroll: Partial<Record<CardPage, Scroll>> = {}

const cardPage = (path: string): CardPage | undefined => (path === "/" || path === "/product" ? path : undefined)

/**
 * Remembers where a card page was scrolled while the address is that page: the router changes the
 * address before it scrolls a new page to the top, and only after this one has rendered when
 * arriving. Coming back to an entry keeps what it saved; the hero's shrink restores it.
 */
function trackScroll(page: CardPage, track?: HTMLElement) {
  const save = () => {
    if (strip(window.location.pathname) !== page) return
    lastScroll[page] = { y: window.scrollY, x: track?.scrollLeft ?? 0 }
    pageScroll[page].set(history.state?._depth, lastScroll[page])
  }
  if (!pageScroll[page].has(history.state?._depth)) save()
  window.addEventListener("scroll", save, { passive: true })
  track?.addEventListener("scroll", save, { passive: true })
  onCleanup(() => {
    window.removeEventListener("scroll", save)
    track?.removeEventListener("scroll", save)
  })
}

/**
 * Settings › Card to page, in reverse: going back to the home page or /product (browser back, or
 * a link there such as the breadcrumb or the logo) shrinks the product page hero back into its
 * card. The page returns at the scroll position it was left at, so the card is where it was.
 */
const moveFocus = (event: KeyboardEvent & { currentTarget: HTMLElement }) => {
    const items = [...event.currentTarget.querySelectorAll<HTMLElement>('[role="menuitem"]')]
    const index = items.indexOf(document.activeElement as HTMLElement)
    const next = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: items.length - 1 }[event.key]
    if (next === undefined) return
    event.preventDefault()
    items[(next + items.length) % items.length]?.focus()
  }

  return (
    <>
      <Switch>
        {/* A phone or tablet: "Download" opens every desktop build. */}
        <Match when={props.slug === "desktop" && mobile()}>
          <div data-component="site-menu" ref={menu}>
            <button
              ref={trigger}
              type="button"
              data-component="site-button"
              aria-haspopup="menu"
              aria-expanded={open() ? "true" : "false"}
              aria-controls={menuID}
              onClick={toggle}
            >
              Download
              <Chevron />
            </button>
            <Show when={open() || staticRender()}>
              <div
                data-slot="menu"
                hidden={!open()}
                id={menuID}
                role="menu"
                aria-label={i18n.t("site.action.desktopDownloads")}
                onKeyDown={moveFocus}
              >
                {buildItems()}
              </div>
            </Show>
          </div>
        </Match>
        <Match when={props.slug === "desktop"}>
          {/* With `split`, a chevron beside the button opens every desktop build, in the same menu as
            the Terminal and Mobile cards. */}
          <Show when={props.split} fallback={desktopButton()}>
            <div data-component="site-split">
              {desktopButton()}
              <div data-component="site-menu" ref={menu}>
                <button
                  ref={trigger}
                  type="button"
                  data-component="site-button"
                  data-slot="split-toggle"
                  aria-label={i18n.t("site.action.moreDesktopDownloads")}
                  aria-haspopup="menu"
                  aria-expanded={open() ? "true" : "false"}
                  aria-controls={menuID}
                  onClick={toggle}
                >
                  <Chevron />
                </button>
                <Show when={open() || staticRender()}>
                  <div
                    data-slot="menu"
                    hidden={!open()}
                    id={menuID}
                    role="menu"
                    aria-label={i18n.t("site.action.desktopDownloads")}
                    onKeyDown={moveFocus}
                  >
                    {buildItems()}
                  </div>
                </Show>
              </div>
            </div>
          </Show>
        </Match>
        {/* A phone or tablet: its own app, one button. */}
        <Match when={props.slug === "mobile" && store()}>{(item) => storeButton(item())}</Match>
        {/* A computer could be next to either phone: both, plainly. */}
        <Match when={props.slug === "mobile" && props.both}>
          <div data-component="site-buttons">
            <For each={stores}>{(item) => (item.soon ? soonButton(item) : storeButton(item))}</For>
          </div>
        </Match>
        {/* Android coming soon: the iPhone app, and a chevron that lists both apps. */}
        <Match when={iosFirst()}>
          <div data-component="site-split">
            {storeButton(ios)}
            <div data-component="site-menu" ref={menu}>
              <button
                ref={trigger}
                type="button"
                data-component="site-button"
                data-slot="split-toggle"
                aria-label={i18n.t("site.action.moreMobileApps")}
                aria-haspopup="menu"
                aria-expanded={open() ? "true" : "false"}
                aria-controls={menuID}
                onClick={toggle}
              >
                <Chevron />
              </button>
              <Show when={open() || staticRender()}>
                <div
                  data-slot=""#;
