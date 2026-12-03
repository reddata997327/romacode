//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/product-hero.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Link } from "@solidjs/meta"
//   import { createEffect, createSignal, Index, on, onCleanup, onMount, Show } from "solid-js"
//   import { useI18n } from "~/context/i18n"
//   import {
//   import { heroVideo } from "./hero-video"
//   import { staticRender } from "~/lib/static-render"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type HeroMedia = String /* HeroFile & { themes?: { light: HeroFile */; // original: type HeroMedia = HeroFile & { themes?: { light: HeroFile
// (translation of export `ProductHero` fell back to source preservation: ';')
pub const PRODUCTHERO_ORIGINAL: &str = r#"export function ProductHero(props: {
  /** A product page's slug: the card that grows into this hero (card-morph.ts). */
  slug?: string
  media: HeroMedia | undefined
  design?: string
}) {
  // The page's colour scheme for the hero's themed files: read while hydrating, so the files match
  // what the hero's inline script picked, then kept in step with the theme and the system setting
  // (on a static page, src/client/islands/product-hero.ts).
  const [scheme, setScheme] = createSignal(pageScheme())
  onMount(() => {
    const sync = () => setScheme(pageScheme())
    const system = matchMedia("(prefers-color-scheme: dark)")
    const observer = new MutationObserver(sync)
    const root = document.querySelector("[data-site]")
    if (root) observer.observe(root, { attributes: true, attributeFilter: ["data-theme"] })
    system.addEventListener("change", sync)
    onCleanup(() => {
      observer.disconnect()
      system.removeEventListener("change", sync)
    })
  })

  return (
    <div
      data-component="product-hero"
      // Dark product footage, for the fixed marks that scroll over it (surface.ts).
      data-surface="dark"
      data-design={props.design}
      data-product={props.slug}
      data-empty={props.media ? undefined : ""}
    >
      {/* Only the chosen video set;"#;
pub fn heroStills(_slug: String) {
    // const file = (theme: string) => `/product-videos/heroes/${slug}-landscape-${theme}.webp`
    //   return { poster: file("light"), themes: { light: { poster: file("light") }, dark: { poster: file("dark") } } }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type HeroFile = { src?: string; poster: string }

/** A hero's files: a video and its poster, one of each per theme, or only the posters for a still. */
 dark: HeroFile } }

/**
 * The hero at the top of a product page (product-page.tsx) and of Browse's page (extension-page.tsx):
 * the poster, then the video over it once it can play. Black when there is no media.
 */
 until it loads the hero shows its backdrop colour. */}
      <Show when={props.media}>
        {(media) => {
          // A hero with a file per theme (videos.ts) leaves its video file out of the server's
          // markup: the script after it picks the theme's before first paint, so only that file
          // is fetched. Hydration keeps the server's attributes; theme changes update them
          // (scheme() reads the same theme).
          const file = () => {
            const themes = media().themes
            if (!themes) return { src: media().src, poster: media().poster }
            const current = scheme()
            return current ? themes[current] : undefined
          }
          // The poster's AVIF and WebP copies (media.tsx): the theme's, and each theme's for the script.
          const poster = () => {
            const current = file()
            return current ? imageSources(current.poster) : undefined
          }
          const themed = (theme: "light" | "dark") => {
            const themes = media().themes
            return themes ? imageSources(themes[theme].poster) : undefined
          }
          return (
            <>
              {/* The hero's poster is the page's largest paint. A themed one is preloaded for the
                  system's scheme, so the browser finds it in the head instead of waiting for the
                  script below to name it (a visitor whose chosen theme differs from the system's
                  also fetches the other, about 10 KB). */}
              <Show
                when={media().themes}
                fallback={<Link rel="preload" as="image" {...posterPreload(media().poster)} fetchpriority="high" />}
              >
                {(themes) => (
                  <>
                    <Link
                      rel="preload"
                      as="image"
                      {...posterPreload(themes().light.poster)}
                      media="(prefers-color-scheme: light)"
                      fetchpriority="high"
                    />
                    <Link
                      rel="preload"
                      as="image"
                      {...posterPreload(themes().dark.poster)}
                      media="(prefers-color-scheme: dark)"
                      fetchpriority="high"
                    />
                  </>
                )}
              </Show>
              {/* Shown as soon as it loads (Site's pre-paint script marks it, before the page's
                  code runs); the video fades in over it once it can play. AVIF then WebP
                  (media.tsx), right-sized for the hero. A themed poster is in the server's markup
                  for the system's scheme (the dark sources match a dark system, the light ones
                  the rest), so the browser finds and loads the right file with no script; the
                  theme script swaps them when the site's chosen theme differs from the
                  system's. Once hydrated, every source follows the page's theme. */}
              <picture data-still>
                <Show when={media().themes && themed("dark")}>
                  {(dark) => (
                    <>
                      <Show when={dark().avif}>
                        <source
                          type="image/avif"
                          media="(prefers-color-scheme: dark)"
                          srcset={poster()?.avif ?? dark().avif}
                          data-light-srcset={themed("light")?.avif}
                          data-dark-srcset={dark().avif}
                          sizes={stillSizes.hero}
                        />
                      </Show>
                      <source
                        media="(prefers-color-scheme: dark)"
                        srcset={poster()?.webp ?? poster()?.src ?? dark().webp ?? dark().src}
                        data-light-srcset={themed("light")?.webp ?? themed("light")?.src}
                        data-dark-srcset={dark().webp ?? dark().src}
                        sizes={stillSizes.hero}
                      />
                    </>
                  )}
                </Show>
                <Show when={imageSources(media().themes?.light.poster ?? media().poster).avif}>
                  <source
                    type="image/avif"
                    srcset={poster()?.avif ?? themed("light")?.avif}
                    data-light-srcset={themed("light")?.avif}
                    data-dark-srcset={themed("dark")?.avif}
                    sizes={stillSizes.hero}
                  />
                </Show>
                <img
                  ref={(img) => img.complete && img.naturalWidth > 0 && img.setAttribute("data-loaded", "")}
                  data-poster
                  src={poster()?.src ?? themed("light")?.src}
                  srcset={poster()?.webp ?? themed("light")?.webp}
                  sizes={stillSizes.hero}
                  data-light={themed("light")?.src}
                  data-dark={themed("dark")?.src}
                  data-light-srcset={themed("light")?.webp}
                  data-dark-srcset={themed("dark")?.webp}
                  width="1920"
                  height={media().themes ? "1200" : "1080"}
                  alt=""
                  aria-hidden="true"
                  fetchpriority="high"
                  onLoad={(event) => event.currentTarget.setAttribute("data-loaded", "")}
                />
              </picture>
              <Show when={media().src}>
                {/* A themed video's poster stays out of the server's markup: a poster attribute
 "#;
