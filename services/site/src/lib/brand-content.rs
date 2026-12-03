//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/brand-content.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Translate } from "~/i18n"
//   import { sentenceGap } from "~/i18n/rich"
//   import { pressEmail } from "~/lib/contact"
//   import { absoluteUrl, blocks, link, type MarkdownContext } from "~/lib/markdown"
//   import { brandAssets, mediaUrl } from "~/lib/media"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn brandContent(_t: Translate) {
    // return {
    //     title: t("brand.title"),
    //     description: t("brand.meta.description"),
    //     hero: {
    //       title: t("brand.heading"),
    //       body: t("brand.subtitle"),
    //       all: { text: t("brand.downloadAll"), href: brandAssets },
    //       // The page's own label
}
pub fn colorFormats(_hex: String) {
    // const rgb = [1, 3, 5].map((index) => parseInt(hex.slice(index, index + 2), 16))
    //   const [r, g, b] = rgb.map((value) => {
    //     const channel = value / 255
    //     return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4
    //   })
    //   const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    //   const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    //   const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    //   const lightness = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s
    //   const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s
    //   const bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
    //   const chroma = Math.hypot(a, bb)
    //   // Greys have no hue; tiny float chroma would print a meaningless angle.
    //   const hue = chroma < 0.0005 ? 0 : ((Math.atan2(bb, a) * 180) / Math.PI + 360) % 360
    //   return {
    //     hex,
    //     rgb: `rgb(${rgb.join(" ")})`,
    //     oklch: `oklch(${(lightness * 100).toFixed(1)}% ${chroma < 0.0005 ? 0 : chroma.toFixed(3)} ${hue === 0 ? 0 : hue.toFixed(1)})`,
    //   }
}
#[derive(Debug, Clone, PartialEq)]
pub enum BadgeFont {
    Sans,
    Mono,
    MonoCaps,
}
impl BadgeFont {
    pub fn as_str(&self) -> &'static str {
        match self {
            BadgeFont::Sans => "sans",
            BadgeFont::Mono => "mono",
            BadgeFont::MonoCaps => "mono caps",
        }
    }
}
pub fn badgeFile(_label: String, _style: String, _theme: String, _size: String /* number | string */, _extension: String /* "svg" | "png" */, _font: String /* BadgeFont = "sans" */) {
    // return `/brand/badges/romacode-${label}-${style}-${theme}-${size}${fontSuffix(font)}.${extension}`
}
pub fn badgeZip(_label: String, _style: String, _font: String /* BadgeFont = "sans" */, _theme: String) {
    // return mediaUrl(
    //     `/brand/badges/romacode-${label}${style ? `-${style}` : ""}${theme ? `-${theme}` : ""}${fontSuffix(font)}.zip`,
    //   )
}
pub fn badgeMarkdown(_label: String, _alt: String, _style: String, _size: String /* number | string */, _font: String /* BadgeFont = "sans" */, _theme____light_: String) {
    // return `[![${alt}](${absoluteUrl(badgeFile(label, style, theme, size, "svg", font))})](https://github.com/reddata997327/romacode)`
}
pub fn badgeHtml(_label: String, _alt: String, _style: String, _size: f64, _font: String /* BadgeFont = "sans" */) {
    // return [
    //     `<a href="https://github.com/reddata997327/romacode">`,
    //     `  <picture>`,
    //     `    <source media="(prefers-color-scheme: dark)" srcset="${absoluteUrl(badgeFile(label, style, "dark", size, "svg", font))}">`,
    //     `    <img alt="${alt}" src="${absoluteUrl(badgeFile(label, style, "light", size, "svg", font))}" height="${size}">`,
    //     `  </picture>`,
    //     `</a>`,
    //   ].join("\n")
}
pub fn brandMarkdown(_context: MarkdownContext) {
    // const content = brandContent(context.t)
    //   return blocks(
    //     `# ${content.hero.title}`,
    //     content.hero.body,
    //     link(content.hero.all.text, content.hero.all.href),
    //     `## ${content.naming.title}`,
    //     content.naming.body,
    //     content.naming.code,
    //     ...content.families.map((family, index) =>
    //       blocks(
    //         `## ${family.title}`,
    //         family.body,
    //         family.assets
    //           .map((asset) => `- ${asset.name}: ${link("PNG", asset.png)}, ${link("SVG", asset.svg)}`)
    //           .join("\n"),
    //         // The app icon and avatars sit in the Logo section.
    //         ...(index === 0
    //           ? [
    //               `### ${content.icons.title}`,
    //               content.icons.body,
    //               content.icons.items
    //                 .map((item) => `- ${item.name}, for ${item.tone} backgrounds: ${link("PNG", item.png)}`)
    //                 .join("\n"),
    //             ]
    //           : []),
    //       ).trimEnd(),
    //     ),
    //     `## ${content.variants.title}`,
    //     content.variants.body,
    //     ...content.variants.groups.map((group) =>
    //       blocks(
    //         `### ${group.name}`,
    //         group.body,
    //         group.rows
    //           .flatMap((row) =>
    //             row.tiles.map(
    //               (tile) =>
    //                 `- ${row.title}, ${tile.name.toLowerCase()}, for ${tile.tone} backgrounds: ${link("PNG", tile.png)}, ${link("SVG", tile.svg)}`,
    //             ),
    //           )
    //           .join("\n"),
    //       ).trimEnd(),
    //     ),
    //     `## ${content.colors.title}`,
    //     content.colors.body,
    //     ...content.colors.palettes.map((palette) =>
    //       blocks(
    //         `### ${palette.name}`,
    //         palette.swatches
    //           .map((swatch) => {
    //             const formats = colorFormats(swatch.hex)
    //             return `- **${swatch.name}**: ${swatch.use}${"ink" in swatch ? ` ${swatch.ink}` : ""} \`${formats.hex}\`, \`${formats.rgb}\`, \`${formats.oklch}\``
    //           })
    //           .join("\n"),
    //       ).trimEnd(),
    //     ),
    //     `## ${content.usage.title}`,
    //     content.usage.body,
    //     `### ${content.usage.clearSpace.title}`,
    //     content.usage.clearSpace.body,
    // // ... (truncated 46 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Brand files at stable public URLs (public/brand/files), so links in /brand.md and the page never
// change between builds. The sources stay in src/asset/brand.
const logoLightPng = "/brand/files/romacode-logo-light.png"
const logoDarkPng = "/brand/files/romacode-logo-dark.png"
const logoLightSquarePng = "/brand/files/romacode-logo-light-square.png"
const logoDarkSquarePng = "/brand/files/romacode-logo-dark-square.png"
const wordmarkLightPng = "/brand/files/romacode-wordmark-light.png"
const wordmarkDarkPng = "/brand/files/romacode-wordmark-dark.png"
const wordmarkSimpleLightPng = "/brand/files/romacode-wordmark-simple-light.png"
const wordmarkSimpleDarkPng = "/brand/files/romacode-wordmark-simple-dark.png"
const logoLightSvg = "/brand/files/romacode-logo-light.svg"
const logoDarkSvg = "/brand/files/romacode-logo-dark.svg"
const logoLightSquareSvg = "/brand/files/romacode-logo-light-square.svg"
const logoDarkSquareSvg = "/brand/files/romacode-logo-dark-square.svg"
const wordmarkLightSvg = "/brand/files/romacode-wordmark-light.svg"
const wordmarkDarkSvg = "/brand/files/romacode-wordmark-dark.svg"
const wordmarkSimpleLightSvg = "/brand/files/romacode-wordmark-simple-light.svg"
const wordmarkSimpleDarkSvg = "/brand/files/romacode-wordmark-simple-dark.svg"
const logoTransparentLightPng = "/brand/files/romacode-logo-transparent-light.png"
const logoTransparentDarkPng = "/brand/files/romacode-logo-transparent-dark.png"
const wordmarkTransparentLightPng = "/brand/files/romacode-wordmark-transparent-light.png"
const wordmarkTransparentDarkPng = "/brand/files/romacode-wordmark-transparent-dark.png"
const wordmarkSolidLightPng = "/brand/files/romacode-wordmark-solid-light.png"
const wordmarkSolidDarkPng = "/brand/files/romacode-wordmark-solid-dark.png"
const logoTransparentLightSvg = "/brand/files/romacode-logo-transparent-light.svg"
const logoTransparentDarkSvg = "/brand/files/romacode-logo-transparent-dark.svg"
const wordmarkTransparentLightSvg = "/brand/files/romacode-wordmark-transparent-light.svg"
const wordmarkTransparentDarkSvg = "/brand/files/romacode-wordmark-transparent-dark.svg"
const wordmarkSolidLightSvg = "/brand/files/romacode-wordmark-solid-light.svg"
const wordmarkSolidDarkSvg = "/brand/files/romacode-wordmark-solid-dark.svg"
const avatarDark1024Png = "/brand/files/romacode-avatar-dark-1024.png"
const avatarLight1024Png = "/brand/files/romacode-avatar-light-1024.png"

/** The brand page copy, shared by the page and its Markdown version. */
 Design mode offers others (brand.agentButton in design-mode.tsx).
      copy: {
        text: "Rules for agent",
        copied: "Rules copied",
      },
    },
    naming: {
      title: "Naming",
      body: "Write Romacode as one word, with a capital O and a capital C. Do not write RomaCode, Roma Code, Romacode AI or Roma-Code.",
      // Names between backticks show as code.
      code: "Use the lowercase `romacode` only in code and package names, such as `romacode-figma` or `@acme/romacode-plugin`.",
    },
    families: [
      {
        title: "Logo",
        body: "The logo on its own, for app icons, avatars and other small spaces. The square versions add padding for places that crop to a square.",
        kind: "logo",
        assets: [
          { name: "Light", file: "romacode-logo-light", tone: "light", png: logoLightPng, svg: logoLightSvg },
          { name: "Dark", file: "romacode-logo-dark", tone: "dark", png: logoDarkPng, svg: logoDarkSvg },
          {
            name: "Square, light",
            file: "romacode-logo-light-square",
            tone: "light",
            png: logoLightSquarePng,
            svg: logoLightSquareSvg,
          },
          {
            name: "Square, dark",
            file: "romacode-logo-dark-square",
            tone: "dark",
            png: logoDarkSquarePng,
            svg: logoDarkSquareSvg,
          },
        ],
      },
      {
        title: "Wordmark",
        body: "The full name in the Romacode letterforms. Use it wherever there is room to spell out the name.",
        kind: "wordmark",
        assets: [
          {
            name: "Light",
            file: "romacode-wordmark-light",
            tone: "light",
            png: wordmarkLightPng,
            svg: wordmarkLightSvg,
          },
          { name: "Dark", file: "romacode-wordmark-dark", tone: "dark", png: wordmarkDarkPng, svg: wordmarkDarkSvg },
        ],
      },
      {
        title: "Simple wordmark",
        body: "A single-color version of the wordmark, for print, embroidery and places that only allow one color.",
        kind: "wordmark",
        assets: [
          {
            name: "Light",
            file: "romacode-wordmark-simple-light",
            tone: "light",
            png: wordmarkSimpleLightPng,
            svg: wordmarkSimpleLightSvg,
          },
          {
            name: "Dark",
            file: "romacode-wordmark-simple-dark",
            tone: "dark",
            png: wordmarkSimpleDarkPng,
            svg: wordmarkSimpleDarkSvg,
          },
        ],
      },
    ],
    icons: {
      title: "Avatars",
      body: "Square 1024px avatars for Slack, Discord, GitHub and other profiles. The background fills the whole square and the logo sits well inside the circle, so they survive a round crop.",
      items: [
        {
          name: "Dark",
          tone: "light",
          file: "romacode-avatar-dark",
          png: avatarDark1024Png,
          kind: "avatar",
        },
        {
          name: "Light",
          tone: "dark",
          file: "romacode-avatar-light",
          png: avatarLight1024Png,
          kind: "avatar",
        },
      ],
    },
    colors: {
      title: "Colors",
      body: "The logo and the wordmark use one ink at three opacities, with a lighter ink for dark backgrounds. The values below are the colors in the standard files. Use them for the logo and the wordmark only, not for other text or backgrounds. Click a value to copy it.",
      // "#;
