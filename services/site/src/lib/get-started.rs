//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/get-started.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { byos } from "~/lib/byos"
//   import { docsUrl } from "~/lib/docs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const freeModels: Vec<&str> = vec!["Big Pickle", "DeepSeek V4.1 Flash Free"];
pub fn getStarted(_route: String /* (path: string) => string */, _consoleHref___route: String) {
    // const links = {
    //     download: route("/product"),
    //     // The docs' list of the free models (its pricing table above mixes in the paid ones).
    //     free: route(docsUrl("/console/models/#free-models")),
    //     subs: route(docsUrl("/providers/")),
    //     go: consoleHref("/console/go"),
    //   }
    //   return {
    //     title: "Get started",
    //     lead: "The easiest wa
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The home page's "Get started" section, before "Bring your own subs": download Romacode, start with
 * the free models, then bring a subscription or use Romacode Go. Shared by the page and its
 * Markdown version. Checked on 2026-11-04:
 * - Free models need no account: with no Romacode key, core plugin/provider/romacode.ts sets the
 *   Romacode provider's key to "public" and turns off every model that costs anything, so only the
 *   free ones are offered (the FAQ: "a set of free models that you can use without creating an
 *   account").
 * - The free models today (models.dev's romacode provider, cost 0, not deprecated): Big Pickle,
 *   DeepSeek V4.1 Flash Free, MiMo-V2.6-Flash Free and a few more; the TUI's
 *   model picker marks them "Free" (tui component/dialog-model.tsx).
 * - Romacode Go is $10/month and Go Plus $40/month (the Console's /console/go page).
 */
/** The free models the site names (models.dev's romacode provider has the full, live list). */
 to start is to download Romacode and use the free models. No account needed. For more, bring your own subscription or use Romacode Go.",
    // Phrases in the lead (and its Design mode options) that link.
    phrases: [
      { text: "download Romacode", href: links.download },
      { text: "free models", href: links.free },
      { text: "your own subscription", href: links.subs },
      { text: "a subscription you already have", href: links.subs },
      { text: "Romacode Go", href: links.go },
    ],
    links,
    freeModels,
    subscriptions: byos.yours.items,
    plans: [
      { name: "Romacode Go", amount: "$10", href: consoleHref("/console/go#console-go-plan-go") },
      { name: "Romacode Go Plus", amount: "$40", href: consoleHref("/console/go#console-go-plan-go-plus") },
    ],
    steps: [
      { title: "Download", line: "Desktop, terminal or mobile." },
      { title: "Use free models", line: "Romacode comes with a set of free models. No account needed." },
      {
        title: "Add more models",
        line: "Bring your own subscription, or use Romacode Go's curated models from $10/month.",
      },
    ],
    sentence:
      "Download Romacode, start with free models, and bring your own subscription or Romacode Go when you want more.",
  }
}"#;
