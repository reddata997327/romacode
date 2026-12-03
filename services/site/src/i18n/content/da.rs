//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/da.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#"{
  products: {
    desktop: {
      name: "Desktop",
      body: "Sessioner, faner, diffs, indbygget browser og udvidelser på macOS, Windows og Linux.",
      action: "Download",
    },
    mobile: {
      name: "Mobile",
      body: "Start, styr og godkend sessioner fra din telefon, uanset hvor du er.",
      action: "Download",
    },
    terminal: {
      name: "Terminal",
      body: "En hurtig terminalbrugerflade, der virker i enhver shell, i enhver editor og på enhver fjernserver.",
      action: "Installer",
    },
    sdk: { body: "Styr Romacode fra dine egne scripts, CI-jobs og værktøjer.", action: "Læs docs" },
    mini: {
      body: "En enkel terminalbrugerflade. Svarene lander i din scrollback, med én prompt nederst.",
      action: "Installer",
    },
  },
  productDetails: {
    desktop: {
      title: "Romacode | Desktopapp til macOS, Windows og Linux",
      description:
        "Kør så mange Romacode-agenter parallelt, som du vil, følg alle ændringer i browseren ved siden af, og fortsæt på en hvilken som helst enhed. Til macOS, Windows og Linux.",
      intro:
        "Kør flere agenter samtidig, hver session i sin egen fane. Gennemgå alle ændringer som diffs, kommentér på de linjer, du vil, og se resultatet i den indbyggede browser. Til macOS, Windows og Linux.",
      showcase: {
        "parallel-agents": {
          title: "Parallelle agenter",
          body: "Start så mange agenter, du vil, og lad dem arbejde parallelt. Skift mellem dem, efterhånden s ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
