//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/announcement.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const announcements_SOURCE: &str = r#"[
  // v2.2.0: "Create, install and share Desktop plugins (experimental)".
  { text: "Create, install and share desktop plugins.", link: "See what's new in 2.2", href: "/changelog/v2.2.0" },
  // v2.2.4: "Persistent Desktop Terminals".
  { text: "Desktop terminals now survive restarts.", link: "See v2.2.4", href: "/changelog/v2.2.4" },
  // v2.2.1: "Generate Images".
  { text: "Agents can now generate images.", link: "See v2.2.1", href: "/changelog/v2.2.1" },
  // The Mobile product page (the carousel marks it new).
  { text: "Steer your sessions from your phone.", link: "Meet Romacode Mobile", href: "/mobile" },
  // v2.2.0: "Refreshed the desktop app experience".
  { text: "A refreshed desktop app.", link: "See what's new in 2.2", href: "/changelog/v2.2.0" },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const announcementCopy_SOURCE: &str = r#"(item: (typeof announcements)[number]) => `${item.text} ${item.link}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The home page's "New" bar: one message per recent feature, each linking to the changelog release
// (or product page) that has it. Checked against the v2.2.0–v2.2.5 release notes on 2026-11-03.
// Design mode offers them as copy options (home.announcement); the first is the default.
/** A message as one line of Design mode copy: the announcement, then its link text. */"#;
