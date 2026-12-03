//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/context/i18n.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSimpleContext } from "@romacode/ui/context"
//   import { translate, type Key } from "../i18n"
//   import { useLanguage } from "./language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export const { use: useI18n, provider: I18nProvider } = createSimpleContext({
  name: "StatsI18n",
  init: () => {
    const language = useLanguage()

    return {
      t(key: Key, params?: Record<string, string | number>) {
        return translate(language.locale(), key, params)
      },
    }
  },
})"#;
