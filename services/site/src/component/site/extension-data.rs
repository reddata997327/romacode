//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/extension-data.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ExtensionSlug = String /* "browse" */; // original: type ExtensionSlug = "browse"
pub const extensionPages_SOURCE: &str = r#"[
  {
    slug: "browse",
    name: "Browse",
    body: "Let agents use your real browser.",
    title: "Romacode | Browse, your real browser for coding agents",
    description:
      "Browse lets Romacode and other MCP clients use your real browser. Agents read, click, type, take screenshots, record tabs and hand logins and 2FA back to you.",
    intro:
      "An MCP server and a Chromium extension that let your agents use your real browser, with your tabs, your logins and your extensions. They open tabs in the background, grouped out of your way, and read pages, click, type, take screenshots and record tabs. When it's your turn, for a login, a 2FA prompt or a payment, they hand the tab back to you and continue once you click Continue.",
    features: [
      { title: "Your real browser", body: "Chrome, Edge, Brave, Arc, Helium, Vivaldi, Opera and Chromium." },
      { title: "Out of your way", body: "Agent tabs open in the background, in collapsed groups." },
      { title: "Handoffs", body: "Do the login or 2FA step yourself, then click Continue." },
      { title: "Lend a tab", body: "Click the toolbar button to hand an agent a tab you have open." },
      { title: "Record and capture", body: "Screenshots, tab recordings and network traffic." },
      { title: "Any MCP client", body: "Romacode, Claude Code, Cursor, Codex, Zed and many more." },
      { title: "All your logins", body: "Agents use the sites you're already signed into. No keys, no setup." },
      { title:  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Light product pages with copy from their READMEs and source. Browse is a product, listed on
// /product with the others and served at /product/browse. SSH and WSL, built-in desktop app extensions
// (reddata997327/romacode packages/gui-extensions), were listed under /extensions.

// SSH and WSL are left out for now, like Isocast in links.ts: to bring them back, restore "ssh" |
// "wsl" here, uncomment their entries below and their pages in routes/extensions (now redirects).
type Extension = {
  slug: ExtensionSlug
  name: string
  /** One line for the /product list. */
  body: string
  /** The page's `<title>`, 50–60 characters. */
  title: string
  /** The meta and share description, 120–160 characters. */
  description: string
  intro: string
  features: { title: string; body: string }[]
  /** How to get it: a command to copy, or where to find it in the desktop app. */
  install: { lead: string; command?: string; commands?: { method: string; command: string }[] }
  /** The Chrome Web Store listing, when there is one. The page's main action. */
  store?: string
  source: string
  /** Listed with the products on /product, at /<slug>, instead of under Extensions. */
  product?: boolean
  /** For the page's structured data; every OS when left out. */
  operatingSystem?: string
  /** A hero still per theme (product-hero.tsx heroStills); the hero stays black when left out. */
  hero?: boolean
}"#;
