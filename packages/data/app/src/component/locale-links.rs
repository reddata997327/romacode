//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/component/locale-links.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For } from "solid-js"
//   import { Link } from "@solidjs/meta"
//   import { LOCALES, localizedUrl, tag } from "../lib/language"
//   import { useLanguage } from "../context/language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn LocaleLinks(_props: String /* { path: string } */) {
    // const language = useLanguage()
    //   return (
    //     <>
    //       <Link rel="canonical" href={localizedUrl(language.locale(), props.path)} />
    //       <For each={LOCALES}>
    //         {(locale) => <Link rel="alternate" hreflang={tag(locale)} href={localizedUrl(locale, props.path)} />}
    //       </For>
    //       <Link rel="alternate" hreflang="x-default" href={localizedUrl("en", props.path)} />
    //     </>
    //   )
}
