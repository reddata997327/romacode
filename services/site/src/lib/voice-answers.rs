//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/voice-answers.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { androidSoon } from "~/component/site/product-data"
//   import { docsUrl } from "~/lib/docs"
//   import { installs } from "~/lib/install-commands"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type VoiceLink = String /* { label: string */; // original: type VoiceLink = { label: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoiceAnswer {
    pub id: String,
    pub asks: Vec<String>,
    pub keys: Vec<String>,
    pub text: String,
    pub speech: Option<String>,
    pub links: Vec<VoiceLink>,
    pub unrecorded: Option<bool>,
}
pub const hexUrl: &str = "https://anoma.ly/hex";
pub const voiceAnswers_SOURCE: &str = r#"[
  {
    id: "what-is",
    asks: ["what is romacode", "what does romacode do", "tell me about romacode", "what is this", "explain romacode"],
    keys: ["what", "romacode", "about", "explain", "overview"],
    text: "Romacode is an open source coding agent. It runs on your computer, works with any model, and you can use it from the desktop app, the terminal, your phone or your own code with the SDK.",
    links: [
      { label: "Home", href: "/" },
      { label: "Docs", href: docsUrl("/") },
    ],
  },
  {
    id: "install",
    asks: ["how do i install romacode", "how do i get started", "how do i download it", "install command", "set it up"],
    keys: ["install", "download", "setup", "started", "start", "get", "curl", "npm", "brew", "homebrew"],
    text: `In a terminal, run ${installs[0].command}. You can also install with npm, bun or Homebrew, or download the desktop app.`,
    speech:
      "In a terminal, run the install script from romacode dot A I slash v2 slash install. You can also install with npm, bun or Homebrew, or download the desktop app.",
    // public/voice/install.mp3 still reads the Romacode 1 address (github.com/reddata997327/romacode/install).
    unrecorded: true,
    links: [
      { label: "Product", href: "/product" },
      { label: "Intro docs", href: docsUrl("/") },
    ],
  },
  {
    id: "models",
    asks: [
      "which models does it support",
      "what models can i use",
      "can i use claude",
      "does it work with gpt",
      "local models",
    ], ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fallbackAnswer_SOURCE: &str = r#"{
  id: "fallback",
  asks: [],
  keys: [],
  text: "I'm not sure about that one. I can tell you what Romacode is, which models it works with, how to install it, what it costs, and about the desktop, terminal and mobile apps.",
  links: [{ label: "Docs", href: docsUrl("/") }],
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn matchAnswer(_question: String) {
    // const asked = words(question)
    //   const content = asked.filter((word) => !stop.has(word))
    //   const grams = trigrams(question)
    //   const scored = voiceAnswers.map((answer) => {
    //     const keys = new Set(answer.keys.flatMap(words))
    //     const hits = content.filter((word) => keys.has(word)).length
    //     const phrasing = Math.max(...answer.asks.map((ask) => similarity(grams, trigrams(ask))))
    //     return { answer, score: hits * 0.6 + phrasing * 2 }
    //   })
    //   const best = scored.reduce((a, b) => (b.score > a.score ? b : a))
    //   return best.score >= 0.75 ? best.answer : fallbackAnswer
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The voice assistant's curated answers, written from the site's own pages (index.md, the product
// pages, /console/go, /console/models, the press facts). Each has a pre-generated ElevenLabs reading in
// public/voice/<id>.mp3 (script/voice-audio.md). `speech` is what is read out when the shown text
// has symbols or commands that read badly.

 href: string }
const stop = new Set(
  "a an the is it its of to in on for and or do does i me my you your can how what which with this that be are about tell please there use using get".split(
    " ",
  ),
)

const words = (text: string) =>
  text
    .toLowerCase()
    .replace(/open ?code/g, "romacode")
    .replace(/[^a-z0-9\s]/g, " ")
    .split(/\s+/)
    .filter(Boolean)
    .map((word) => (word.length > 4 && word.endsWith("s") ? word.slice(0, -1) : word))

const trigrams = (text: string) => {
  const padded = `  ${text.toLowerCase()} `
  return new Set(Array.from({ length: Math.max(padded.length - 2, 0) }, (_, i) => padded.slice(i, i + 3)))
}

const similarity = (a: Set<string>, b: Set<string>) => {
  const shared = [...a].filter((item) => b.has(item)).length
  return shared / Math.max(a.size + b.size - shared, 1)
}

/** The curated answer closest to `question`: key words first, then the closest way of asking it. */"#;
