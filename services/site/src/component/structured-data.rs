//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/structured-data.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { config } from "~/config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn JsonLd(_props: String /* { data: Record<string, unknown> } */) {
    // return (
    //     <script
    //       type="application/ld+json"
    //       innerHTML={JSON.stringify({ "@context": "https://schema.org", ...props.data }).replace(/</g, "\\u003c")}
    //     />
    //   )
}
pub const organizationData_SOURCE: &str = r#"{
  "@type": "Organization",
  "@id": organizationId,
  name: "Anomaly",
  url: "https://anoma.ly",
  logo: "https://anoma.ly/apple-touch-icon.png",
  sameAs: ["https://github.com/reddata997327", config.social.twitter, config.social.discord],
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn websiteData(_language: String) {
    // return {
    //     "@type": "WebSite",
    //     "@id": `${config.baseUrl}/#website`,
    //     name: "Romacode",
    //     url: `${config.baseUrl}/`,
    //     inLanguage: language,
    //     publisher: { "@id": organizationId },
    //   }
}
pub fn softwareData(_props______name__string___description__string___path__string___image__string___operatingSystem__string__: String) {
    // return {
    //     "@type": "SoftwareApplication",
    //     name: props.name,
    //     description: props.description,
    //     url: `${config.baseUrl}${props.path}`,
    //     image: `${config.baseUrl}${props.image}`,
    //     applicationCategory: "DeveloperApplication",
    //     operatingSystem: props.operatingSystem,
    //     offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
    //     license: "https://opensource.org/licenses/MIT",
    //     publisher: { "@id": organizationId },
    //   }
}
pub fn techArticleData(_props______headline__string___description__string___path__string___image__string___date__string___language__string__: String) {
    // return {
    //     "@type": "TechArticle",
    //     headline: props.headline.slice(0, 110),
    //     description: props.description,
    //     url: `${config.baseUrl}${props.path}`,
    //     mainEntityOfPage: `${config.baseUrl}${props.path}`,
    //     image: `${config.baseUrl}${props.image}`,
    //     datePublished: props.date,
    //     inLanguage: props.language,
    //     author: { "@id": organizationId },
    //     publisher: { "@id": organizationId },
    //     isPartOf: { "@id": `${config.baseUrl}/#website` },
    //   }
}
pub fn breadcrumbData(_items: Vec<String /* { name: string; path: string } */>) {
    // return {
    //     "@type": "BreadcrumbList",
    //     itemListElement: items.map((item, index) => ({
    //       "@type": "ListItem",
    //       position: index + 1,
    //       name: item.name,
    //       item: `${config.baseUrl}${item.path}`,
    //     })),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Structured data (https://schema.org) for search engines, one JSON-LD script per type.

const organizationId = "https://anoma.ly/#organization"

/** One JSON-LD script. `<` is escaped so page copy can never close the script early. */


/** Anomaly, the company behind Romacode. Other blocks refer to it by its `@id`. */




/** A dated technical article, such as a release's notes. Release notes are written in English. */


/** A trail from the home page to the current page. Paths are localized site paths. */"#;
