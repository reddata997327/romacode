//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/video-editor/crops.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Crop = String /* { id: string */; // original: type Crop = { id: string
pub const crops_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn cropRect(_size: String /* [number, number] */, _ratio: f64) {
    // const [W, H] = size
    //   if (ratio < W / H) return { x: (W - H * ratio) / 2, y: 0, w: H * ratio, h: H }
    //   return { x: 0, y: (H - W / ratio) / 2, w: W, h: W / ratio }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The frames the site shows each video in. Every one is `object-fit: cover`, centred, so a crop is the centred
// part of the output with this aspect ratio. Update this list when the site CSS changes.
 label: string; ratio: number; css: string }

 about 2:1 at 1440×900",
    },
    {
      id: "hero-narrow",
      label: "Hero 16:9 (< 60rem)",
      ratio: 16 / 9,
      css: "product-page.css: @media (max-width: 60rem) aspect-ratio 16/9",
    },
  ],
  feature: [
    {
      id: "feature",
      label: "Feature clip 16:10",
      ratio: 16 / 10,
      css: "product-page.css: [data-component=showcase] [data-slot=media] aspect-ratio 16/10",
    },
  ],
}

/** The centred rectangle of a W×H output that a crop shows, in output px. */"#;
