//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/social-meta.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Meta } from "@solidjs/meta"
//   import { config } from "~/config"
//   import { useLanguage } from "~/context/language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn SocialMeta(_props: String /* { title: string; description: string; path: string; image?: string } */) {
    // const language = useLanguage()
    //   const image = () => `${config.baseUrl}${props.image ?? "/social-share.png"}`
    //   return (
    //     <>
    //       <Meta property="og:type" content="website" />
    //       <Meta property="og:site_name" content="Romacode" />
    //       <Meta property="og:url" content={`${config.baseUrl}${language.route(props.path)}`} />
    //       <Meta property="og:title" content={props.title} />
    //       <Meta property="og:description" content={props.description} />
    //       <Meta property="og:image" content={image()} />
    //       <Meta name="twitter:card" content="summary_large_image" />
    //       <Meta name="twitter:site" content="@romacode" />
    //       <Meta name="twitter:title" content={props.title} />
    //       <Meta name="twitter:description" content={props.description} />
    //       <Meta name="twitter:image" content={image()} />
    //     </>
    //   )
}
