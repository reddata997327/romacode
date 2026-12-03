//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/it.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#"{
  products: {
    desktop: {
      name: "Desktop",
      body: "Sessioni, schede, diff, browser integrato ed estensioni su macOS, Windows e Linux.",
      action: "Scarica",
    },
    mobile: {
      name: "Mobile",
      body: "Avvia, guida e approva le sessioni dal telefono, ovunque tu sia.",
      action: "Scarica",
    },
    terminal: {
      name: "Terminal",
      body: "Un'interfaccia da terminale veloce che funziona in qualsiasi shell, editor o server remoto.",
      action: "Installa",
    },
    sdk: {
      body: "Controlla Romacode dai tuoi script, job di CI e strumenti.",
      action: "Leggi i docs",
    },
    mini: {
      body: "Un'interfaccia da terminale essenziale. Le risposte restano nella cronologia, con un solo prompt in basso.",
      action: "Installa",
    },
  },
  productDetails: {
    desktop: {
      title: "Romacode | App desktop per macOS, Windows e Linux",
      description:
        "Esegui in parallelo tutti gli agenti Romacode che vuoi, controlla ogni modifica nel browser a fianco e riprendi il lavoro da qualsiasi dispositivo. Per macOS, Windows e Linux.",
      intro:
        "Esegui più agenti in parallelo, ogni sessione nella propria scheda. Esamina i diff, commenta qualsiasi riga e controlla il risultato nel browser integrato. Per macOS, Windows e Linux.",
      showcase: {
        "parallel-agents": {
          title: "Agenti in parallelo",
          body: "Avvia tutti gli agenti che vuoi e lasciali lavorare in parallelo. Passa dal ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
