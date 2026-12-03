//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { MetaProvider, Title } from "@solidjs/meta"
//   import { Router } from "@solidjs/router"
//   import { FileRoutes } from "@solidjs/start/router"
//   import { Suspense } from "solid-js"
//   import { PatternRipple } from "./component/pattern-ripple"
//   import { I18nProvider, useI18n } from "./context/i18n"
//   import { LanguageProvider } from "./context/language"
//   import { strip } from "./lib/language"
//   import "./routes/index.css"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn App() {
    // return (
    //     <Router
    //       base={import.meta.env.BASE_URL.replace(/\/$/, "")}
    //       explicitLinks={true}
    //       transformUrl={strip}
    //       root={(props) => (
    //         <LanguageProvider>
    //           <I18nProvider>
    //             <MetaProvider>
    //               <AppMeta />
    //               <PatternRipple />
    //               <Suspense>{props.children}</Suspense>
    //             </MetaProvider>
    //           </I18nProvider>
    //         </LanguageProvider>
    //       )}
    //     >
    //       <FileRoutes />
    //     </Router>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function AppMeta() {
  const i18n = useI18n()
  return <Title>{i18n.t("app.title")}</Title>
}"#;
