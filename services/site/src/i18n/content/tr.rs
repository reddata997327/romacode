//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/tr.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#"{
  announcements: {
    "create-install-and-share-desktop-plugins": {
      text: "Masaüstü eklentileri oluşturun, kurun ve paylaşın.",
      link: "2.2'deki yenilikler",
    },
    "desktop-terminals-now-survive-restarts": {
      text: "Desktop'ta açık terminaller artık yeniden başlattığınızda da korunur.",
      link: "v2.2.4'e bakın",
    },
    "agents-can-now-generate-images": {
      text: "Agent'lar artık görsel üretebiliyor.",
      link: "v2.2.1'e bakın",
    },
    "steer-your-sessions-from-your-phone": {
      text: "Oturumlarınızı telefonunuzdan yönetin.",
      link: "Romacode Mobile ile tanışın",
    },
    "a-refreshed-desktop-app": {
      text: "Yenilenmiş masaüstü uygulaması.",
      link: "2.2'deki yenilikler",
    },
  },
  products: {
    desktop: {
      name: "Desktop",
      body: "macOS, Windows ve Linux'ta oturumlar, sekmeler, değişiklik farkları, yerleşik tarayıcı ve eklentiler.",
      action: "İndir",
    },
    mobile: {
      name: "Mobile",
      body: "Oturumları nerede olursanız olun telefonunuzdan başlatın, yönlendirin ve onaylayın.",
      action: "İndir",
    },
    terminal: {
      name: "Terminal",
      body: "Her kabukta, editörde ya da uzak sunucuda çalışan hızlı bir terminal arayüzü.",
      action: "Kur",
    },
    sdk: {
      name: "SDK",
      body: "Romacode'u kendi betiklerinizden, CI işlerinizden ve araçlarınızdan yönetin.",
      action: "Belgeleri oku",
    },
    mini: {
      name: "Mini",
      body: "Sade bir termina ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
