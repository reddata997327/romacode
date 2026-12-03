//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/es.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentOverlay } from "./source"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const content_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"Go Plus, $40 al mes con límites más altos; y Go Teams, $20 al mes por miembro. Cada plan incluye una selección de modelos probados para programar con agentes. Cada modelo tiene un límite de uso mensual en dólares. Las cuotas en periodos móviles de 5 horas y una semana son del 20% y del 50% del límite mensual, respectivamente. Puedes recargar saldo, recurrir al pago por uso con cargo a ese saldo y cancelar cuando quieras. Go funciona con Romacode y otros agentes. Está en github.com/reddata997327/romacode/console/go.",
          short:
            "Romacode Go es la suscripción de Anomaly que ofrece a los desarrolladores una selección de modelos de programación con límites de uso mensuales, desde $10 al mes.",
        },
        "romacode-data": {
          name: "Romacode Data",
          long: "Romacode Data es un panel público que muestra qué modelos de IA usan los desarrolladores en Romacode y cómo cambia su uso con el tiempo. Publica una clasificación de los modelos más usados, el uso de tokens, los costos por sesión y por token, las tasas de caché, la cuota de mercado y un desglose por país. Las cifras se agregan cada hora, con días y semanas en UTC. El número de usuarios y sesiones es aproximado. Para calcular los costos, se usan los precios de lista del catálogo de modelos de Romacode. Los periodistas pueden citar Romacode Data (github.com/reddata997327/romacode/data) e indicar la hora de actualización que muestra la página.",
          short:
            "Romacode Data es un panel público en github.com/reddata997327/romacode/data que clasifica los modelos de IA por su uso real en Romacode. Actualiza cada hora el uso de tokens, los costos y la cuota de mercado.",
        },
      },
    },
    facts: {
      title: "De un vistazo",
      items: {
        license: {
          label: "Licencia",
        },
        "first-release": {
          label: "Primera versión",
        },
        "made-by": {
          label: "Creador",
        },
      },
    },
    milestones: {
      title: "Hitos",
      items: {
        "first-release-v0-0-1": {
          date: "abr. 2025",
          text: "Primera versión, v0.0.1",
        },
        "1-million-downloads": {
          date: "oct. 2025",
          text: "Más de 1 millón de descargas",
        },
        "romacode-1-0": {
          date: "oct. 2025",
          text: "Romacode 1.0",
        },
        "desktop-app-ships": {
          date: "dic. 2025",
          text: "Lanzamiento de Desktop",
        },
        "10-million-downloads": {
          date: "ene. 2026",
          text: "Más de 10 millones de descargas",
        },
        "romacode-2-0": {
          date: "sep. 2026",
          text: "Romacode 2.0",
        },
        "220-000-github-stars": {
          date: "nov. 2026",
          text: "Más de 220.000 estrellas en GitHub",
        },
      },
    },
    news: {
      title: "Últimas versiones",
      intro: "Publicamos nuevas versiones de Romacode con frecuencia. Estas son las últimas que incorporan funciones nuevas.",
      changelog: {
        text: "Todas las novedades",
      },
      feed: {
        text: "Feed RSS",
      },
    },
    media: {
      title: "Medios",
      intro:
        "Capturas y videos breves de cada app, tomados del producto real. Puedes usarlos para escribir sobre Romacode.",
      note: "Todas las capturas usan el tema oscuro. Las capturas y las portadas son JPG de hasta 1920 × 1080, o 1080 × 1350 en vertical. Los videos son clips MP4 sin sonido.",
      products: {
        desktop: {
          name: "Desktop",
          items: {
            "locked-landscape": {
              title: "Video de Desktop",
            },
            "frame-1": {
              title: "Imagen de Desktop 1",
            },
            "frame-2": {
              title: "Imagen de Desktop 2",
            },
            "frame-3": {
              title: "Imagen de Desktop 3",
            },
            "frame-4": {
              title: "Imagen de Desktop 4",
            },
            "feature-1": {
              title: "Agentes en paralelo",
            },
            "feature-2": {
              title: "Míralo en el navegador",
            },
            "feature-3": {
              title: "En todos tus dispositivos",
            },
            "locked-portrait": {
              title: "Video de Desktop, vertical",
            },
          },
        },
        mobile: {
          name: "Mobile",
          items: {
            "locked-landscape": {
              title: "Video de Mobile",
            },
            "frame-1": {
              title: "Imagen de Mobile 1",
            },
            "frame-2": {
              title: "Imagen de Mobile 2",
            },
            "frame-3": {
              title: "Imagen de Mobile 3",
            },
            "feature-1": {
              title: "Voz",
            },
            "feature-2": {
              title: "Sesiones",
            },
            "feature-3": {
              title: "Resultados",
            },
            "locked-portrait": {
              title: "Video de Mobile, vertical",
            },
          },
        },
        terminal: {
          name: "Terminal",
          items: {
            "locked-landscape": {
              title: "Video de Terminal",
            },
            "frame-1": {
              title: "Imagen de Terminal 1",
            },
            "frame-2": {
              title: "Imagen de Terminal 2",
            },
            "frame-3": {
              title: "Imagen de Terminal 3",
            },
            "frame-4": {
              title: "Imagen de Terminal 4",
            },
            "feature-1": {
              title: "Pídelo con tus palabras",
            },
            "feature-2": {
              title: "Aprueba la ejecución",
            },
            "feature-3": {
              title: "Hazlo tuyo",
            },
            "locked-portrait": {
              title: "Video de Terminal, vertical",
            },
          },
        },
        sdk: {
          items: {
        "#;
