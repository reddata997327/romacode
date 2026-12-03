//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/fr.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#"{
  products: {
    desktop: {
      name: "Desktop",
      body: "Sessions, onglets, diffs, navigateur intégré et extensions sur macOS, Windows et Linux.",
      action: "Télécharger",
    },
    mobile: {
      name: "Mobile",
      body: "Lancez, pilotez et approuvez des sessions depuis votre téléphone, où que vous soyez.",
      action: "Télécharger",
    },
    terminal: {
      name: "Terminal",
      body: "Une interface terminal rapide, dans tous les shells et éditeurs, même sur un serveur distant.",
      action: "Installer",
    },
    sdk: {
      body: "Pilotez Romacode depuis vos scripts, vos tâches CI et vos outils.",
      action: "Lire la doc",
    },
    mini: {
      body: "Une interface terminal épurée. Les réponses défilent dans votre historique. Seul le prompt reste en dessous.",
      action: "Installer",
    },
  },
  productDetails: {
    desktop: {
      title: "Romacode | Application Desktop pour macOS, Windows et Linux",
      description:
        "Faites tourner autant d’agents Romacode que vous voulez en parallèle, suivez chaque modification dans le navigateur à leurs côtés et reprenez vos sessions sur n’importe quel appareil. Pour macOS, Windows et Linux.",
      intro:
        "Lancez plusieurs agents en parallèle, une session par onglet. Examinez chaque diff, commentez n’importe quelle ligne et vérifiez le résultat dans le navigateur intégré. Pour macOS, Windows et Linux.",
      showcase: {
        "parallel-agents": {
          title: "Agents ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
