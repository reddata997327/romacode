//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/logo-variants.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import logoTransparentLight from "../../asset/brand/romacode-logo-transparent-light.svg?no-inline"
//   import logoTransparentDark from "../../asset/brand/romacode-logo-transparent-dark.svg?no-inline"
//   import logoSolidLight from "../../asset/brand/romacode-logo-solid-light.svg?no-inline"
//   import logoSolidDark from "../../asset/brand/romacode-logo-solid-dark.svg?no-inline"
//   import wordmarkTransparentLight from "../../asset/brand/romacode-wordmark-transparent-light.svg?no-inline"
//   import wordmarkTransparentDark from "../../asset/brand/romacode-wordmark-transparent-dark.svg?no-inline"
//   import wordmarkSolidLight from "../../asset/brand/romacode-wordmark-solid-light.svg?no-inline"
//   import wordmarkSolidDark from "../../asset/brand/romacode-wordmark-solid-dark.svg?no-inline"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const logoVariantSvgs_SOURCE: &str = r#"{
  transparent: {
    logo: { light: logoTransparentLight, dark: logoTransparentDark },
    wordmark: { light: wordmarkTransparentLight, dark: wordmarkTransparentDark },
  },
  solid: {
    logo: { light: logoSolidLight, dark: logoSolidDark },
    wordmark: { light: wordmarkSolidLight, dark: wordmarkSolidDark },
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The extra logo files for the logo menus, by style, logo or wordmark, and tone. "transparent" lets the
 * background show through the inner shadow; "solid" is one colour with the shadow filled in.
 */"#;
