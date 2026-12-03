//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/home-markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { products } from "~/component/site/product-data"
//   import { siteLinks } from "~/component/site/links"
//   import { navDefaults } from "~/component/site/settings"
//   import { byos } from "~/lib/byos"
//   import { getStarted } from "~/lib/get-started"
//   import { homeContent, linkPhrases } from "~/lib/home-content"
//   import { blocks, inlineHtmlToMarkdown, link, richToMarkdown, type MarkdownContext } from "~/lib/markdown"
//   import { productActionMarkdown } from "~/lib/product-markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn homeMarkdown(_context: MarkdownContext) {
    // const content = homeContent(context.t, context.route, context.consoleRoute)
    //   const links = siteLinks(context.t, context.route, context.consoleRoute)
    //   const start = getStarted(context.route, context.consoleRoute)
    //
    //   return blocks(
    //     `# ${content.hero.title}`,
    //     content.hero.subtitle.join(" "),
    //     `${content.companies.label}, including at ${content.companies.items.map((item) => item.name).join(", ")}.`,
    //     "## Products",
    //     ...products.map((product) =>
    //       blocks(
    //         `### ${link(product.name, context.route(`/${product.slug}`))}${"isNew" in product && product.isNew ? ` (${context.t("home.banner.badge")})` : ""}`,
    //         product.body,
    //         productActionMarkdown(product.slug, context),
    //       ).trimEnd(),
    //     ),
    //     `## ${content.what.title}`,
    //     richToMarkdown(content.what.lead),
    //     content.what.features.map((feature) => `- **${link(feature.title, feature.href)}:** ${feature.body}`).join("\n"),
    //     `## ${start.title}`,
    //     richToMarkdown(linkPhrases(start.lead, start.phrases)),
    //     `Free models today include ${start.freeModels.join(", ")}. ${start.plans.map((plan) => `${link(plan.name, plan.href)}: ${plan.amount}/month`).join(". ")}.`,
    //     `## ${byos.title}`,
    //     `${byos.headline} ${richToMarkdown(
    //       linkPhrases(
    //         byos.line,
    //         byos.planLinks.map((text) => ({ text, href: context.consoleRoute(byos.plansHref) })),
    //       ),
    //     )}`,
    //     `## ${content.tools.title}`,
    //     richToMarkdown(content.tools.lead),
    //     `Works with MCP servers for ${content.tools.items.map((item) => item.name).join(", ")} and more.`,
    //     `## ${content.openSource.title}`,
    //     inlineHtmlToMarkdown(content.openSource.lead),
    //     content.openSource.stats.map((stat) => `- ${stat.label}: ${stat.value}`).join("\n"),
    //     `## ${content.console.title}`,
    //     `**${content.console.headline}**`,
    //     content.console.body,
    //     `${link(content.console.cta.text, content.console.cta.href)}.`,
    //     "---",
    //     [
    //       ...links.nav.filter((item) => navDefaults.some((entry) => entry.id === item.id && entry.visible)),
    //       links.github,
    //       ...links.secondary,
    //       links.status,
    //     ]
    //       .map((item) => `- ${link(item.label, item.href)}`)
    //       .join("\n"),
    //     `© ${new Date().getFullYear()} ${link("Anomaly", "https://anoma.ly")}`,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The home page as Markdown, for `/index.md` and the in-page Markdown view. */"#;
