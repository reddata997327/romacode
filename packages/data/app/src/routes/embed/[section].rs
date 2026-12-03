//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/embed/[section].rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Link, Meta, Title } from "@solidjs/meta"
//   import { createAsync, query, useLocation, useParams } from "@solidjs/router"
//   import { createEffect, createMemo, onCleanup, Show } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import { useI18n } from "../../context/i18n"
//   import { useLanguage } from "../../context/language"
//   import { baseUrl } from "../../lib/language"
//   import { loadHomePage } from "../../lib/page-data"
//   import { drawShareCard, loadShareFonts, mainLength, shareSizes, type ShareCard } from "../../share/card"
//   import { readEmbed, shareTitle } from "../../share/embed"
//   import { cardLogos, loadShareLogos } from "../../share/logos"
//   import { homeShareCard } from "../../share/sections"
//   import { setStatsPageCacheHeaders } from "../stats-cache"
//   import "./embed.css"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Embed() {
    // const params = useParams()
    //   const location = useLocation()
    //   const i18n = useI18n()
    //   const language = useLanguage()
    //   const event = getRequestEvent()
    //   if (event) {
    //     setStatsPageCacheHeaders(event.response.headers)
    //     // Any site may frame an embed; nothing else on /data opts in.
    //     event.response.headers.set("Content-Security-Policy", "frame-ancestors *")
    //     event.response.headers.set("X-Robots-Tag", "noindex")
    //   }
    //   const embed = createMemo(() => readEmbed(params.section ?? "", new URLSearchParams(location.search)))
    //   const data = createAsync(() => getData())
    //   const card = createMemo<ShareCard | undefined>(() => {
    //     const section = embed().section
    //     const value = data()
    //     if (!section || !value) return undefined
    //     const draft = homeShareCard(language.locale(), section, value, embed().view)
    //     return draft && { ...draft, updatedAt: value.updatedAt, url: "github.com/reddata997327/romacode/data" }
    //   })
    //   const title = () => shareTitle(language.locale(), embed().section ?? "top-models")
    //   const oembed = () =>
    //     `${baseUrl}/data/oembed?format=json&url=${encodeURIComponent(`${baseUrl}${location.pathname}${location.search}`)}`
    //
    //   let canvas: HTMLCanvasElement | undefined
    //   createEffect(() => {
    //     const value = card()
    //     const options = embed().options
    //     const target = canvas
    //     if (!target || !value) return
    //     const ctx = target.getContext("2d")
    //     if (!ctx) return
    //     target.width = shareSizes[options.size][0]
    //     target.height = shareSizes[options.size][1]
    //     const still = () => drawShareCard(ctx, value, options, Infinity)
    //     let frame = 0
    //     let cancelled = false
    //     onCleanup(() => {
    //       cancelled = true
    //       cancelAnimationFrame(frame)
    //     })
    //     void Promise.all([loadShareFonts(), loadShareLogos(cardLogos(value.chart))]).then(() => {
    //       if (cancelled) return
    //       still()
    //       if (matchMedia("(prefers-reduced-motion: reduce)").matches) return
    //       // The animation plays each time the card comes into view and stops, on the finished card, when it leaves.
    //       const length = mainLength(value, options)
    //       const play = () => {
    //         const start = performance.now()
    //         const tick = () => {
    //           const time = (performance.now() - start) / 1000
    //           if (time >= length) return still()
    //           drawShareCard(ctx, value, options, time)
    //           frame = requestAnimationFrame(tick)
    //         }
    //         frame = requestAnimationFrame(tick)
    //       }
    //       const observer = new IntersectionObserver(([entry]) => {
    //         cancelAnimationFrame(frame)
    //         if (entry?.isIntersecting) return play()
    // // ... (truncated 33 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const getData = query(async () => {
  "use server"
  return loadHomePage()
}, "getEmbedHomeData")

/**
 * A section's share card on its own, for an iframe on another site (share/embed.ts). It plays the card's animation
 * when it scrolls into view and rests on the finished card, silently, and opens the section on Romacode Data when
 * clicked.
 */"#;
