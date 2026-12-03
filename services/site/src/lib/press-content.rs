//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/press-content.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { products, type ProductSlug } from "~/component/site/product-data"
//   import { productDetails } from "~/component/site/product-details"
//   import { config } from "~/config"
//   import type { Translate } from "~/i18n"
//   import { brandAssets } from "~/lib/media"
//   import { pressEmail } from "~/lib/contact"
//   import type { ChangelogRelease } from "~/lib/changelog"
//   import pressMedia from "../../public/press-media/manifest.json"
//   import { blocks, link, richToMarkdown, type MarkdownContext } from "~/lib/markdown"
//   import { rich } from "~/i18n/rich"
//   import { mediaUrl } from "~/lib/media"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn pressContent(_t: Translate, _route: String /* (path: string) => string */) {
    // return {
    //     title: "Romacode | Press kit with company facts and brand assets",
    //     description:
    //       "The Romacode press kit, with facts about Romacode and Anomaly, the company behind it, plus logos and wordmarks to download and a contact for press questions.",
    //     hero: { title: "Press", body: "Facts, brand assets and contacts for writing about Romacode and Anomaly." },
    //     company: {
    //       title: "About Anomaly",
    //       lead: "Anomaly is the company behind Romacode. It builds open source tools for developers.",
    //       more: "Other projects include SST and RomaTui, all open source on [GitHub](github).",
    //       // Facts checked on 2026-11-02 against each project's site, README and the GitHub API
    //       // (gh api repos/reddata997327/<repo>): stars, MIT licence and repo creation date. Star counts
    //       // are rounded down. Models.dev counts come from https://models.dev/api.json (8,938 models,
    //       // 235 providers, written as 200+ like the rest of the site). Each description is tuned to wrap to exactly three lines at 1280 and 1440
    //       // wide (378 and 330px columns); re-measure after changing the copy.
    //       projects: [
    //         {
    //           name: "Romacode",
    //           body: "The open source coding agent, with apps for desktop, the terminal and mobile, and an SDK. MIT licensed, 220,000+ GitHub stars.",
    //           href: "https://github.com/reddata997327/romacode",
    //         },
    //         {
    //           name: "SST",
    //           body: "A framework to build full-stack apps on your own infrastructure. MIT licensed, open since 2020, with over 26,000 GitHub stars.",
    //           href: "https://github.com/reddata997327/romacode",
    //         },
    //         {
    //           name: "RomaTui",
    //           body: "A library for terminal UIs in TypeScript, React or Solid, with a core in Zig. Romacode uses it in production. Over 13,000 GitHub stars.",
    //           href: "https://romatui.com",
    //         },
    //         {
    //           name: "Models.dev",
    //           body: "An open source database of AI model specs, pricing and capabilities, with a public API. It lists 8,900+ models from 200+ providers.",
    //           href: "https://models.dev",
    //         },
    //         {
    //           name: "Hex",
    //           body: "Voice dictation for Mac, Windows and Linux. Hex transcribes on your device and pastes into any app, so audio never leaves it.",
    //           href: "https://anoma.ly/hex",
    //         },
    //         {
    //           name: "OpenTunnel",
    //           body: "A CLI and SDK that give apps on your machine a public HTTPS URL. TLS ends on your machine, so the relay never sees plaintext.",
    //           href: "https://opentunnel.xyz",
    //         },
    //       ],
    //       learnMore: "To learn more, go to [anoma.ly](site).",
    //       links: { github: "https://github.com/reddata997327", site: "https://anoma.ly" },
    //     },
    //     about: {
    //       title: "About Romacode",
    //       body: "Descriptions of Romacode and its products in long and short versions, ready to copy.",
    //       // Both versions name the products in the site's order (products in product-data.ts): desktop,
    //       // terminal, mobile, SDK.
    //       boilerplate: {
    //         long: `Romacode is an open source coding agent. It comes as a desktop app, a terminal UI, a mobile app and an SDK, and it works with models from any provider, including Claude, GPT and Gemini. Romacode is MIT licensed and made by Anomaly. It has over ${config.github.starsFormatted.full} GitHub stars and more than ${config.stats.contributors.replace("+", "")} contributors, and over ${config.stats.monthlyUsers.replace("M", " million")} developers use it every month.`,
    //         short:
    //           "Romacode is an open source coding agent by Anomaly, with apps for desktop, the terminal and mobile, and an SDK.",
    //       },
    //       // More products, checked on 2026-11-04 against the live github.com/reddata997327/romacode/console, /console/go and /data pages,
    // // ... (truncated 178 lines)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PressMediaItem {
    pub id: String,
    pub kind: String /* "image" | "video" */,
    pub title: String,
    pub image: String,
    pub video: Option<String>,
    pub thumb: String,
    pub width: f64,
    pub height: f64,
}
pub fn pressReleases(_releases: Vec<ChangelogRelease>, _route: String /* (path: string) => string */, _locale____en_US_: String) {
    // return releases
    //     .filter((release) => release.notes.features.length > 0)
    //     .slice(0, 5)
    //     .map((release) => ({
    //       tag: release.tag,
    //       href: route(`/changelog/${release.tag}`),
    //       // Dates on this page: "Oct 30, 2026" for days and "Oct 2026" for months (the milestones).
    //       date: new Date(release.date).toLocaleDateString(locale, {
    //         month: "short",
    //         day: "numeric",
    //         year: "numeric",
    //         timeZone: "UTC",
    //       }),
    //       features: release.notes.features.map((feature) => feature.title),
    //     }))
}
pub fn pressMarkdown(_context: MarkdownContext) {
    // const content = pressContent(context.t, context.route)
    //   const company = content.company
    //   const releases = pressReleases(context.releases ?? [], context.route)
    //   return blocks(
    //     `# ${content.hero.title}`,
    //     content.hero.body,
    //     `## ${content.about.title}`,
    //     content.about.body,
    //     ...[{ name: "Romacode", ...content.about.boilerplate }, ...content.about.products].flatMap((product) => [
    //       `### ${product.name}`,
    //       "#### Long version",
    //       product.long,
    //       "#### Short version",
    //       product.short,
    //     ]),
    //     `## ${content.facts.title}`,
    //     content.facts.items.map((fact) => `- ${fact.label}: ${fact.value}`).join("\n"),
    //     `## ${content.milestones.title}`,
    //     content.milestones.items.map((item) => `- ${item.date}: ${item.text}`).join("\n"),
    //     `## ${content.product.title}`,
    //     content.product.items.map((product) => `- **${link(product.name, product.href)}:** ${product.body}`).join("\n"),
    //     `## ${content.news.title}`,
    //     content.news.intro,
    //     releases.length > 0 &&
    //       releases
    //         .map(
    //           (release) =>
    //             `- ${release.date}, ${link(release.tag, release.href)}: **${release.features[0]}**${release.features
    //               .slice(1)
    //               .map((feature) => ` · ${feature}`)
    //               .join("")}`,
    //         )
    //         .join("\n"),
    //     `${link(content.news.changelog.text, content.news.changelog.href)} · ${link(content.news.feed.text, content.news.feed.href)}`,
    //     `## ${content.media.title}`,
    //     content.media.intro,
    //     content.media.note,
    //     content.media.products
    //       .map(
    //         (product) =>
    //           `- **${product.name}** (${link(`all ${product.name} media`, product.zip.href)}, ${product.zip.size}): ${product.items
    //             .map((item) => `${link(item.title, item.video ?? item.image)}`)
    //             .join(", ")}`,
    //       )
    //       .join("\n"),
    //     `## ${content.brand.title}`,
    //     `${content.brand.before}${link(content.brand.link.text, content.brand.link.href)}${content.brand.after}`,
    //     content.brand.usage,
    //     link(content.brand.all.text, content.brand.all.href),
    //     content.people.items.length > 0 && `## ${content.people.title}`,
    //     content.people.items.length > 0 &&
    //       content.people.items.map((person) => `- **${person.name}**, ${person.role}. ${person.bio}`).join("\n"),
    //     `## ${company.title}`,
    //     company.lead,
    //     richToMarkdown(rich(company.more, company.links)),
    //     company.projects.map((project) => `- **${link(project.name, project.href)}:** ${project.body}`).join("\n"),
    //     richToMarkdown(rich(company.learnMore, company.links)),
    //     `## ${content.anomalyLogo.title}`,
    //     content.anomalyLogo.body,
    //     content.anomalyLogo.assets
    // // ... (truncated 19 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The press kit copy, shared by the page and its Markdown version. `route` localizes a site path. */


/**
 * A product's media, all from the real product: stills (script/press-media.sh picks the frames),
 * then the films and showcase clips with their posters. The films are the "locked" set: real
 * Romacode UI (and the native iOS app for Mobile) in locked-off shots joined by hard cuts; the
 * showcase clips are the product page's feature clips.
 */
function mediaItems(slug: ProductSlug, name: string): PressMediaItem[] {
  const videos = "/product-videos"
  const thumb = (id: string) => `/press-media/thumbs/${slug}-${id}.jpg`
  const film = (set: "locked", aspect: "landscape" | "portrait", title: string) => ({
    id: `${set}-${aspect}`,
    kind: "video" as const,
    title,
    image: `${videos}/${set}/${slug}-${aspect}.jpg`,
    video: mediaUrl(`${videos}/${set}/${slug}-${aspect}.mp4`),
    thumb: thumb(`${set}-${aspect}`),
    width: aspect === "landscape" ? 1920 : 1080,
    height: aspect === "landscape" ? 1080 : 1350,
  })
  return [
    film("locked", "landscape", `${name} film`),
    ...pressMedia[slug].frames.map((_, index) => ({
      id: `frame-${index + 1}`,
      kind: "image" as const,
      title: `${name} still ${index + 1}`,
      image: `/press-media/frames/${slug}-frame-${index + 1}.jpg`,
      thumb: thumb(`frame-${index + 1}`),
      width: 1920,
      height: 1080,
    })),
    ...productDetails[slug].showcase.slice(0, 3).map((clip, index) => ({
      id: `feature-${index + 1}`,
      kind: "video" as const,
      title: clip.title,
      image: `${videos}/features/${slug}-${index + 1}.jpg`,
      video: mediaUrl(`${videos}/features/${slug}-${index + 1}.mp4`),
      thumb: thumb(`feature-${index + 1}`),
      width: 1600,
      height: 1000,
    })),
    film("locked", "portrait", `${name} film, portrait`),
  ]
}

function megabytes(bytes: number) {
  return `${Math.round(bytes / 1_000_000)} MB`
}

/** The newest releases that add features, each with its feature titles. */


// Longer than the carousel copy in product-data.ts, and tuned to wrap to exactly three lines at
// 1280 and 1440 wide (378 and 330px columns); re-measure after changing it. Sources: productDetails in product-details.ts
// (desktop tabs, diffs and built-in browser; terminal shells, remote servers and permissions; mobile
// voice calls and approvals; SDK typed client, sessions, prompts and event stream).
const productPress: Record<ProductSlug, string> = {
  desktop:
    "Run several agents at once, each in its own tab, on macOS, Windows and Linux. Review every change as a diff and preview it.",
  terminal:
    "A terminal UI that works in any shell, editor or remote server. See each edit as a diff and choose which commands run on their own.",
  mobile:
    "The newest Romacode app. Call a session to talk to the agent, then review and approve its changes from your phone, anywhere.",
  sdk: "A typed TypeScript client for scripts, CI jobs and your own tools. Create sessions, send prompts and stream every event as it lands.",
}

/** The press kit as Markdown: every section, whatever the page's Settings show. */"#;
