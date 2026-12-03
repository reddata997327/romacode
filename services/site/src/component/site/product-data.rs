//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/product-data.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { docsUrl } from "~/lib/docs"
//   import { isMobile, requestPlatform } from "~/lib/platform"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sdkDocs_SOURCE: &str = r#"docsUrl("/build/sdk/")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sdkSnippet_SOURCE: &str = r#"[
  `<span data-k>import</span> <span data-p>{</span> <span data-v>Romacode</span> <span data-p>}</span>`,
  `  <span data-k>from</span> <span data-s>"@romacode/sdk"</span>`,
  ``,
  `<span data-k>await using</span> <span data-v>oc</span> <span data-o>=</span>`,
  `  <span data-k>await</span> Romacode<span data-p>.</span><span data-f>create</span><span data-p>()</span>`,
  `<span data-k>const</span> <span data-v>s</span> <span data-o>=</span>`,
  `  <span data-k>await</span> <span data-v>oc</span><span data-p>.</span>sessions<span data-p>.</span><span data-f>create</span><span data-p>()</span>`,
  `<span data-k>await</span> <span data-v>oc</span><span data-p>.</span>sessions<span data-p>.</span><span data-f>prompt</span><span data-p>({</span>`,
  `  sessionID<span data-p>:</span> <span data-v>s</span><span data-p>.</span>id<span data-p>,</span>`,
  `  text<span data-p>:</span> <span data-s>"Fix failing tests"</span><span data-p>,</span>`,
  `<span data-p>})</span>`,
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, PartialEq)]
pub enum ProductSlug {
    Desktop,
    Terminal,
    Mobile,
    Sdk,
}
impl ProductSlug {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProductSlug::Desktop => "desktop",
            ProductSlug::Terminal => "terminal",
            ProductSlug::Mobile => "mobile",
            ProductSlug::Sdk => "sdk",
        }
    }
}
pub type MoreSlug = String /* "mini" */; // original: type MoreSlug = "mini"
pub type PageSlug = String /* ProductSlug | MoreSlug */; // original: type PageSlug = ProductSlug | MoreSlug
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductsItem {
    pub slug: String,
    pub name: String,
    pub body: String,
    pub action: String,
    pub isNew: String,
}

pub fn products() -> Vec<ProductsItem> {
    vec![
        ProductsItem { slug: "desktop", name: "Desktop", body: "Sessions, tabs, diffs, built-in browser, and extensions on macOS, Windows and Linux.", action: "Download", isNew: "" },
        ProductsItem { slug: "terminal", name: "Terminal", body: "A fast terminal UI that works in any shell, editor or remote server.", action: "Install", isNew: "" },
        ProductsItem { slug: "mobile", name: "Mobile", body: "Start, steer and approve sessions from your phone, wherever you are.", action: "Download", isNew: "true" },
        ProductsItem { slug: "sdk", name: "SDK", body: "Drive Romacode from your own scripts, CI jobs and tools.", action: "Read docs", isNew: "" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MoreProductsItem {
    pub slug: String,
    pub name: String,
    pub body: String,
    pub action: String,
}

pub fn moreProducts() -> Vec<MoreProductsItem> {
    vec![
        MoreProductsItem { slug: "mini", name: "Mini", body: "A minimal terminal interface. Replies print into your scrollback, with one prompt below.", action: "Install" },
    ]
}
pub const allProductPages_SOURCE: &str = r#"[...products, ...moreProducts]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const productPages_SOURCE: &str = r#"allProductPages.filter((product) => product.slug !== "mini")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const extensions_SOURCE: &str = r#"{
  name: "Extensions",
  body: "Use Romacode inside VS Code, or in Zed and other editors through ACP.",
  action: "Install",
  href: "https://marketplace.visualstudio.com/items?itemName=sst-dev.romacode",
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const androidStatus_SOURCE: &str = r#""available" as "coming-soon" | "available""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const androidSoon_SOURCE: &str = r#"androidStatus === "coming-soon""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const mobileStores_SOURCE: &str = r#"[
  {
    platform: "iOS",
    label: "App Store",
    device: "iPhone",
    href: "https://apps.apple.com/us/app/romacode/id6788226734",
    soon: false,
    /** True for a TestFlight beta, whose links open in a new tab and carry the TestFlight badge. */
    beta: false,
  },
  {
    platform: "Android",
    label: "Google Play",
    device: "Android",
    href: "https://play.google.com/store/apps/details?id=ai.romacode.mobilecode",
    soon: androidSoon,
    beta: false,
  },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductAreasItem {
    pub desktop: String,
    pub terminal: String,
    pub mobile: String,
    pub sdk: String,
}

pub fn productAreas() -> Vec<ProductAreasItem> {
    vec![
        ProductAreasItem { desktop: "[\"desktop\"]", terminal: "[\"terminal\"]", mobile: "[\"mobile\"]", sdk: "[\"sdk\"]" },
    ]
}
// Original TypeScript signature (returns T[]).
pub fn deviceOrder(_items: Vec<String /* readonly T */>) {
    // if (!isMobile(requestPlatform())) return [...items]
    //   return [...items.filter((item) => item.slug === "mobile"), ...items.filter((item) => item.slug !== "mobile")]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Product copy shared by the carousel, the product pages and the Markdown versions of the pages.
// Product order rule: copy that lists the products names them as desktop, terminal, mobile, SDK.



/** Where the SDK's "Read docs" action leads: the @romacode/sdk docs (the in-process host). */
// The real v2 @romacode/sdk API (packages/sdk README, github.com/reddata997327/romacode/docs/build/sdk), trimmed from
// the script in the SDK video. `sessions.create()` without a location uses the working directory.
// Lines stay within 32 characters so the card sizes code to its width.
/** The products after the carousel's four, with pages of their own and cards on /product. */
/** Every product with a page. */
/**
 * The products, in the order the carousel shows them. This is the site-wide product order: any copy
 * that lists the products names them as desktop, terminal, mobile, SDK.
 */
/**
 * The products /product lists after the carousel's four, in this order. Copy follows each one's
 * README and docs: Mini is `romacode mini` (packages/tui/src/mini).
 */
/** Every product with a page, including Mini, which has a page (/mini) but is not listed. */
/**
 * The products listed on /product, in the site's product order: its grid (the home carousel's four),
 * the arrow keys on product pages, the footer, search and llms.txt. Mini stays reachable by URL
 * only.
 */
/**
 * Settings › Extensions card: Romacode inside editors. The VS Code extension is sdks/vscode
 * (publisher sst-dev); Zed and other ACP clients run `romacode acp` (docs: /cli/acp).
 */
/**
 * The Android app's status, the one switch for every Android mention on the site. "available"
 * links Google Play from the download buttons, menus and sheets and the Download sections, and
 * lists Android in the structured data's operating systems and the copy. "coming-soon" lists
 * Android as "Coming soon" with no link and leads every visitor with the iPhone app instead.
 */
/**
 * Where to get the mobile apps: iPhone on the App Store, Android on Google Play. `soon` lists a store
 * as "Coming soon", with no link.
 */
/**
 * The changelog areas (keys in `/changelog?area=`) for each product: its product page lists the
 * newest entries with notes there and links to the changelog with the same filter. Core notes (the
 * shared server and agent) are on the changelog for everyone and would fill every product's list.
 * Mobile has no area in the release notes yet, so its page says it is new. Mini has no
 * area, so its page leaves the changelog out.
 */
/**
 * The products in the order this visitor sees them: on a phone or tablet Mobile comes first and
 * Desktop second, so the app they can install leads; computers keep the default order. Reads the
 * request's platform (requestPlatform), so the server and the first render agree.
 */"#;
