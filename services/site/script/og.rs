//! Rust counterpart of the TypeScript module `romacode/services/site/script/og.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createHash } from "node:crypto"
//   import { mkdir, readdir, rm } from "node:fs/promises"
//   import path from "node:path"
//   import satori from "satori"
//   import sharp from "sharp"
//   import { decompress } from "wawoff2"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Renders the link preview card (1200×630 PNG) for every public page into public/og/ and writes
// src/lib/og-images.json, which maps each page's path to its card (src/lib/og.ts, ShareMeta).
// Runs before `vite dev` and `vite build`. A card's file name ends in a hash of its PNG, so a new
// title, image or template gives it a new URL and link previews refresh. Cards are English at
// every locale.
//
// OG Studio (a local design tool) can replace any card. For each page it makes an English PNG, an
// optional MP4 for og:video and an optional PNG for each locale, and writes a manifest to
// src/asset/og-studio/manifest.json. Pages in that manifest use its files; every other page renders
// here. A version 2 manifest has a `base` (/files/site/og): OG Studio uploads the files to the
// files bucket there (MEDIA.md) and only the manifest is in git, so pages link `${base}/<file>`
// and nothing is copied. A manifest without `base` (version 1) keeps its files beside it, and they
// are copied into public/og/.
//
// This file is the cards' source of truth. The layout is David's template frame in Paper (the
// "OG images" file, frame "/ — dark"): a grid of #2e2e2e lines at x 72, 900 and 1128 and y 72,
// 557 and 629, the logo icon in the top-left cell, the title and a description of at most two
// lines centred in the band between the lines, and a 300 × 630 image on the right. The image is a
// real still (a product card cover, a clip frame or a page rendered headless by
// script/og-stills.ts) projected onto a tilted plane, like the site's angled card cuts.






const root = path.resolve(import.meta.dir, "..")
const out = path.join(root, "public/og")
const STUDIO = "src/asset/og-studio"

const W = 1200
const H = 630
const IMAGE = { left: 900, width: 300 }
const INK = "#f2f2f2"
const RULE = "#2e2e2e"
// The site's LogoIcon (component/site/marks.tsx) in the template's foreground colour.
const icon = `<svg xmlns="http://www.w3.org/2000/svg" width="240" height="300" viewBox="0 0 240 300"><path d="M180 240H60V120H180V240Z" fill="#4b4b4b"/><path fill-rule="evenodd" d="M180 60H60V240H180V60ZM240 300H0V0H240V300Z" fill="#f2f2f2"/></svg>`
const TEXT = { left: 137, width: 699, title: 112, description: 32, line: 48, gap: 28 }

/** Where a still sits: its crop in source pixels and the tilted plane it's projected onto. */
type Shot = {
  file: string
  crop: [left: number, top: number, width: number, height: number]
  /** The plane's height in card pixels before perspective, and where its near edge sits in the image area. */
  height: number
  left: number
  /** Degrees: yaw (negative turns the right side away), pitch and roll. */
  turn: [y: number, x: number, z: number]
}

type Card = { path: string; title: string; description: string; shows: string; shot: Shot | "orb" }

const covers = "public/product-videos/card-loops"
const stills = "src/asset/og"
// The near edge shows a little inside the grid line and the plane runs off the right, as the
// angled card cuts do, so a crop puts what the card should show at its left.
const angled = (file: string, crop: Shot["crop"], height: number): Shot => ({
  file,
  crop,
  height,
  left: 34,
  turn: [-28, 8, -3],
})

const cards: Card[] = [
  {
    path: "/",
    title: "Romacode",
    description: "The open source coding agent for your desktop, the terminal, your phone and your own code.",
    shows: "the home page with the desktop, terminal, mobile and SDK product cards, at an angle",
    shot: angled(`${stills}/home.jpg`, [290, 20, 1150, 860], 470),
  },
  {
    path: "/product",
    title: "Product",
    description: "One agent on your desktop, the terminal, your phone and in your own code.",
    shows: "the product page's grid of product cards, at an angle",
    shot: angled(`${stills}/product.jpg`, [290, 40, 1150, 860], 470),
  },
  {
    path: "/desktop",
    title: "Desktop",
    description: "Run several agents at once, review every change as a diff and preview it.",
    shows: "the desktop app's start screen with Claude Opus 5.5 selected, at an angle",
    shot: angled(`${covers}/desktop.webp`, [20, 340, 1024, 600], 330),
  },
  {
    path: "/mobile",
    title: "Mobile",
    description: "Start and steer your coding sessions from your phone.",
    shows: "the mobile app's dotted voice orb",
    shot: "orb",
  },
  {
    path: "/terminal",
    title: "Terminal",
    description: "A fast terminal UI that works in any shell, editor or remote server.",
    shows: "the terminal UI's blue themes dialog, at an angle",
    shot: angled(`${stills}/terminal.jpg`, [40, 170, 1500, 680], 360),
  },
  {
    path: "/sdk",
    title: "SDK",
    description: "Drive Romacode from your own scripts, CI jobs and tools in TypeScript.",
    shows: "TypeScript code that creates an Romacode client with the SDK, at an angle",
    shot: angled(`${covers}/sdk.webp`, [100, 420, 964, 440], 300),
  },
  {
    path: "/mini",
    title: "Mini",
    description: "A minimal terminal interface. Replies print into your own scrollback.",
    shows: "Romacode Mini in a terminal with Claude Opus 5.5, at an angle",
    shot: angled(`${covers}/mini.webp`, [250, 540, 680, 260], 150),
  },
  {
    path: "/product/browse",
    title: "Browse",
    description: "Let your agents use your real browser, with your tabs and logins.",
    shows: "the desktop app setting up the Browse extension, at an angle",
    shot: angled("public/product-videos/features/desktop-3.jpg", [812, 60, 788, 900], 470),
  },
  {
    path: "/docs",
    title: "Docs",
    description: "Install Romacode, connect a provider and find your way around.",
    shows: "the docs intro page with its sidebar and install commands, at an angle",
    shot: angled(`${stills}/docs.jpg`, [0, 0, 1100, 900], 470),
  },
  {
    path: "/press",
    title: "Press",
    description: "Facts, brand assets and contacts for writing about Romacode.",
    shows: "the press kit's media section with stills of each app, at an angle",
    shot: angled(`${st"#;
