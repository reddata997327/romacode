//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/product-details.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { androidSoon, type PageSlug } from "./product-data"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// export const productDetails (no initializer in original)

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The product pages' own copy, apart from product-data.ts so the pages that only list the products
// (every page loads the nav and the carousel's data) don't download it.


/**
 * The product page below the intro: the showcase clips (the fourth only with Settings › Feature
 * clips count "4"), then short feature points (none on Desktop and Mobile).
 */
 the carousel card keeps the short one.
    intro: string
    features: { title: string; body: string }[]
    showcase: { title: string; body: string; clip?: string }[]
    /** False shows the showcase as text, its clips neither shown nor loaded. */
    showcaseMedia?: false
  }
> = {
  desktop: {
    title: "Romacode | Desktop app for macOS, Windows and Linux",
    description:
      "Run as many Romacode agents as you want in parallel, see every change in a browser beside them and pick them up on any device. For macOS, Windows and Linux.",
    operatingSystem: "macOS, Windows, Linux",
    intro:
      "Run several agents at once, each session in its own tab. Review every change as a diff, comment on any line, and check the result in the built-in browser. For macOS, Windows and Linux.",
    // The page shows only its four key features (6 Nov 2026), with no feature points below them.
    features: [],
    showcase: [
      {
        title: "Parallel agents",
        clip: "/product-videos/features/desktop-1",
        body: "Start as many agents as you want and let them all work in parallel. Jump between them as they finish.",
      },
      {
        title: "See it in the browser",
        clip: "/product-videos/features/desktop-3",
        body: "Your app opens in a browser beside the agent, so you both see every change land.",
      },
      {
        title: "On every device",
        clip: "/product-videos/features/desktop-4",
        body: "Start agents across all your devices, and pick them up from the desktop app, the terminal or your phone.",
      },
      // No footage yet: the row shows a placeholder until its clip lands.
      {
        title: "Extend it",
        body: "Connect your tools and services so the agent can work with anything. Or have Romacode build plugins for itself, with their own UI in the sidebar.",
      },
    ],
  },
  terminal: {
    title: "Romacode | Terminal UI for the open source coding agent",
    description:
      "A fast terminal UI for Romacode that works in any shell, editor or remote server. Describe what you want, see each edit as a diff and approve commands.",
    operatingSystem: "macOS, Linux, Windows",
    intro:
      "A fast terminal UI that works in any shell, editor or remote server. Describe what you want in plain words, watch each edit land as a diff, and choose which commands run on their own.",
    features: [
      { title: "Any terminal", body: "Works in any shell, in your editor's terminal or on a remote server." },
      { title: "Diffs in the timeline", body: "See each edit as a diff in the timeline, as the agent makes it." },
      { title: "Pick up later", body: "Continue the last session with -c, or any with -s." },
      { title: "One-off runs", body: "romacode run sends one message and prints the reply." },
      { title: "Agents and commands", body: "Switch agents with shift+tab and open every command with ctrl+p." },
      { title: "Auto-approve", body: "Run with --auto to allow every action you haven't denied." },
      { title: "Any server", body: "Connect to an Romacode server by URL with --server." },
      { title: "Usage stats", body: "romacode stats shows shareable usage statistics." },
    ],
    showcase: [
      {
        title: "Ask in plain words",
        clip: "/product-videos/features/terminal-1",
        body: "Type what you want, and the agent shows its plan as it works.",
      },
      {
        title: "Approve what runs",
        clip: "/product-videos/features/terminal-2",
        body: "Edits show as diffs, and commands wait for your permission.",
      },
      {
        title: "Make it yours",
        clip: "/product-videos/features/terminal-3",
        body: "Switch themes in a keystroke, from the default to tokyonight and more.",
      },
      {
        title: "Mini",
        clip: "/product-videos/features/terminal-4",
        body: "Run romacode mini and replies print into your own scrollback.",
      },
    ],
  },
  mobile: {
    title: "Romacode | Mobile, your coding sessions on your phone",
    description: "Start and steer Romacode sessions from your phone. Talk to the agent while it runs on your computer.",
    // Android joins when it is available (androidStatus).
    operatingSystem: androidSoon ? "iOS" : "iOS, Android",
    intro:
      "Start and steer sessions from your phone, wherever you are. Call a session and talk to the agent, or open any session to pick up where you left off, all on Romacode running on your own computer.",
    // The page shows only its four clips for now (5 Nov 2026). The grid's points, checked against
    // the iOS app's What's New entries (reddata997327/romacode-ios), are kept here to bring back:
    // "Every computer" takes two taps (the drawer title, then the server), and muting leaves
    // notifications on (it skips Catch Up, the unread dot and the badge), so both need new copy.
    // { title: "Notify when done", body: "Get a short summary when a session you started finishes." },
    // { title: "Pair from anywhere", body: "Connect from any network with romacode pair --remote." },
    // { title: "Every computer", body: "Switch between the computers you've paired in one tap." },
    // { title: "Siri and Shortcuts", body: "Start a call or a session from Siri or Control Center." },
    // { title: "Follow along", body: "Watch the timeline update as the agent works." },
    // { title: "Your computer", body: "Connects to Romacode running on your own machine." },
    // { title: "Share sheet", body: "Share anything to a session without opening the app." },
    // { title: "Mute sessions", body: "Keep a se"#;
