//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/companions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useArea } from "~/i18n/content"
//   import { appsSource } from "~/i18n/content/areas/apps"
//   import { useI18n } from "~/context/i18n"
//   import { useLanguage } from "~/context/language"
//   import "./companions.css"
//   import { For, Show } from "solid-js"
//   import { NewTab } from "./icons"
//   import { anomalyApps, appLink } from "./links"
//   import { SectionHeading } from "./on-this-page"
//   import { siteSettings } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Companions() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const appCopy = useArea("apps", appsSource)
    //   return (
    //     <section data-component="block" data-slot="product-companions" data-section="companions">
    //       <SectionHeading id="works-with-romacode" title={i18n.t("site.companions")} label />
    //       <div data-component="companions" data-design="companionStyle" data-style={siteSettings.companionStyle}>
    //         <ul data-slot="track">
    //           <For each={anomalyApps}>
    //             {(app) => {
    //               const link = appLink(app, language.route)
    //               const target = link.external ? "_blank" : undefined
    //               const rel = link.external ? "noopener" : undefined
    //               return (
    //                 <li data-component="companion">
    //                   {/* The icon and name are one link, the row's only stop
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * "Works great with Romacode": Anomaly's apps in one row (icon, name and category), the same on
 * every product page. On phones the row scrolls sideways. The `companionStyle` setting swaps the
 * ruled grid for grey tiles or a ruled list.
 */
 the row is its target. */}
                  <a data-slot="link" href={link.href} target={target} rel={rel}>
                    <span data-slot="icon" aria-hidden="true">
                      <img src={app.icon} width="56" height="56" alt="" loading="lazy" />
                    </span>
                    <span data-slot="name">
                      {app.name}
                      <Show when={link.external}>
                        <NewTab />
                      </Show>
                    </span>
                  </a>
                  <span data-slot="category">{appCopy()[app.id].category}</span>
                </li>
              )
            }}
          </For>
        </ul>
      </div>
    </section>
  )
}"#;
