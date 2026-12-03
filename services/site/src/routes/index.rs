//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { joinSentences, rich, sentenceGap } from "~/i18n/rich"
//   import "./index.css"
//   import "~/component/site/hero-title.css"
//   import { rollsByCharacter, titleCells } from "~/component/site/hero-title"
//   import { Title, Meta } from "@solidjs/meta"
//   import {
//   import { ConsoleField } from "~/component/site/console-field"
//   import { ChevronRight, ExternalArrow } from "~/component/site/icons"
//   import { LogoWall } from "~/component/site/logo-wall"
//   import { revealMotion, washStartTime, washStep } from "~/component/site/reveal"
//   import { createWash } from "~/component/site/use-wash"
//   import { OpenSourceFork } from "~/component/site/open-source-fork"
//   import { OpenSourceProof } from "~/component/site/open-source-proof"
//   import { ConsoleWidget } from "~/component/site/console-widget"
//   import {
//   import ProductsArrows from "~/component/site/products-arrows"
//   import { ProviderLogos } from "~/component/site/provider-logos"
//   import { PhoneFeatures } from "~/component/site/phone-features"
//   import { byos } from "~/lib/byos"
//   import { localize, useArea } from "~/i18n/content"
//   import { announcementsSource } from "~/i18n/content/areas/announcements"
//   import "~/component/site/byos.css"
//   import { ByosOptionLeads, ByosOptions } from "~/component/site/byos-options"
//   import { getStarted } from "~/lib/get-started"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Home() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const markdown = useMarkdown("/", (context, pages) => pages.homeMarkdown(context))
    //   useHomeOrder()
    //   const [statsVisible, setStatsVisible] = createSignal(false)
    //   // Live repo numbers (lib/github.ts), streamed in under the config's numbers.
    //   const repo = pageData(() => repoStats())
    //
    //   const heroVariant = () => siteSettings.hero
    //   // Console layout "block" is the whole section, so it sets the panel option and the name on the
    //   // left itself: older saved Console and Console label values can't break it. "off" still hides it.
    //   const consoleSection = () =>
    //     siteSettings.consoleLayout === "block" && siteSettings.consoleSection !== "off"
    //       ? "panel"
    //       : siteSettings.consoleSection
    //   const content = createMemo(() => homeContent(i18n.t, language.route, language.consoleRoute))
    //   // Its own meta description (140–155 characters). Until a locale translates it, the locale keeps
    //   // the tagline and hero subtitle it already has in its language.
    //   const description = () =>
    //     i18n.translated("home.meta.description")
    //       ? i18n.t("home.meta.description")
    //       : joinSentences([i18n.t("app.meta.description"), ...content().hero.subtitle])
    //   const title = () => designCopy("home.hero.title", content().hero.title)
    //   const subtitleParts = () => designCopy("home.hero.subtitle", content().hero.subtitle.join("\n")).split("\n")
    //
    //   // The open source numbers start as they approach the window (a fifth of a window early), so they
    //   // are already spinning when they come into view; the avatars' wash follows once the wall itself
    //   // is in view, never before the numbers (on a static page, src/client/islands/home.ts). Already on
    //   // screen at load, they start 300ms after the page's code runs. With reduced motion the numbers
    //   // simply show. The stats render twice when the live numbers stream in after the page (first with
    //   // the config's numbers), so a second one joins a start already set.
    //   const [openSourceStart, setOpenSourceStart] = createSignal<number>()
    //   const observeStats = (element: HTMLDListElement) => {
    //     if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return setStatsVisible(true)
    //     if (openSourceStart() !== undefined) return
    //     let first = true
    //     const statsObserver = new IntersectionObserver(
    //       (entries) => {
    //         const initial = first
    //         first = false
    //         if (!entries.some((entry) => entry.isIntersecting)) return
    //         statsObserver.disconnect()
    //         const at = washStartTime(initial)
    //         setOpenSourceStart(at)
    //         setTimeout(() => setStatsVisible(true), Math.max(0, at - performance.now()))
    //       },
    //       { rootMargin: "0px 0px 20% 0px" },
    //     )
    //     statsObserver.observe(element)
    //     onCleanup(() => statsObserver.disconnect())
    //   }
    //
    //   // The open source stats, with the stars and contributors live from GitHub when it answered. The
    //   // contributors round down to whole thousands ("1K+") to fit the column; the exact count is in the
    //   // open source proof.
    //   const openSourceStats = (live?: RepoStats) => {
    //     const values = [
    //       live?.stars ? new Intl.NumberFormat("en-US", { notation: "compact" }).format(live.stars) : undefined,
    //       live?.contributors
    //         ? live.contributors < 1000
    // // ... (truncated 270 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Settings › Hero text and Stats pick these in development; production shows the static title and
// the slot stats, so the rolling chunk isn't built.
const HeroTitle = import.meta.env.DEV
  ? lazy(() => import("~/component/site/rolling").then((module) => ({ default: module.HeroTitle })))
  : () => undefined
const RollingStat = import.meta.env.DEV
  ? lazy(() => import("~/component/site/rolling").then((module) => ({ default: module.RollingStat })))
  : () => undefined
// Only rendered inside the settings panel, so it loads with it.
// Settings rows are a development tool (component/site/settings-panel.tsx), left out of production.
const PageSettings = import.meta.env.DEV ? lazy(() => import("~/component/site/page-settings")) : () => undefined


          <Show
            when={
              designCopy("home.openSource.lead", stripTags(content().openSource.lead)) !==
              stripTags(content().openSource.lead)
            }
            fallback={
              <p data-slot="lead" data-design-copy="home.openSource.lead" innerHTML={content().openSource.lead} />
            }
          >
            <p data-slot="lead" data-design-copy="home.openSource.lead">
              {designCopy("home.openSource.lead", stripTags(content().openSource.lead))}
            </p>
          </Show>
          <Suspense
            fallback={
              <>
                {openSourceStats()}
                <Show when={siteSettings.ossProof === "stats"}>
                  <OpenSourceProof layout="stats" pending start={openSourceStart()} />
                </Show>
              </>
            }
          >
            {openSourceStats(repo())}
            <Show when={siteSettings.ossProof === "stats"}>
              <OpenSourceProof layout="stats" stats={repo()} start={openSourceStart()} />
            </Show>
          </Suspense>
        </div>
        <Show when={import.meta.env.DEV || siteSettings.ossVariant === "fork"}>
          <OpenSourceFork />
        </Show>
      </section>

      <Show when={siteSettings.ossProof === "section"}>
        <section
          data-component="block"
          data-section="openSourceProof"
          data-design="openSourceColumns spacer spacerLength spacerCount spacerStartDash spacerStartGap spacerCurve ditherHeight ditherOrientation ditherDirection ditherLength ditherPixel ditherPattern ditherDensity ditherOpacity ditherCurve ditherLine"
          data-columns={siteSettings.openSourceColumns.charAt(0)}
        >
          <h2 data-slot="label">{i18n.t("home.openSource.builtInTheOpen")}</h2>
          <div data-slot="body">
            <Suspense fallback={<OpenSourceProof layout="section" pending />}>
              <OpenSourceProof layout="section" stats={repo()} />
            </Suspense>
          </div>
        </section>
      </Show>

      <section
        data-component="block"
        data-section="console"
        data-design="consoleSection consoleHeight consoleColumns consoleCopyColumns consoleLabel consoleLayout"
        data-columns={siteSettings.consoleColumns.charAt(0)}
        data-copy-columns={copyColumnsAttribute(siteSettings.consoleCopyColumns, siteSettings.consoleColumns)}
        data-console={consoleSection()}
        data-console-height={siteSettings.consoleHeight}
        data-console-label={siteSettings.consoleLayout === "block" ? "left" : siteSettings.consoleLabel}
        data-console-layout={siteSettings.consoleLayout}
        style={{ "--clearing-strength": siteSettings.consoleClearing / 100 }}
      >
        {/* Shown instead of the eyebrow when Console label is "left"; both render so the setting
            only switches an attribute. */}
        <h2 data-slot="label">{content().console.title}</h2>
        <Show when={consoleSection() === "slim"}>
          <div data-slot="slim">
            <ConsoleField dot={1} />
            <h3>{content().console.slimHeadline}</h3>
            <div data-slot="actions">
              <a href={content().console.sales.href} data-component="site-button" data-variant="neutral">
                {content().console.sales.text}
              </a>
              <a href={content().console.cta.href} rel="external" data-component="site-button">
                {content().console.cta.text}
              </a>
            </div>
          </div>
        </Show>
        <div data-slot="console">
          <ConsoleField dot={consoleSection() === "inline" ? 1 : 2} />
          <div data-slot="copy">
            <h2 data-slot="eyebrow">{content().console.title}</h2>
            <h3>{content().console.headline}</h3>
            <p>{content().console.body}</p>
            <div data-slot="actions">
              <a href={content().console.cta.href} rel="external" data-component="site-button">
                {content().console.cta.text}
              </a>
            </div>
          </div>
        </div>
      </section>

      <Show when={consoleSection() === "corner"}>
        <ConsoleWidget
          title={content().console.title}
          headline={content().console.headline}
          cta={content().console.cta}
        />
      </Show>
    </Site>
  )
}

/**
 * Settings › Announcement: a "New" bar level with the logo, over the hero's three card columns
 * (in the page's flow on phones). It always renders; the site root's data-home-announcement (set
 * before first paint for a saved value) opens it, and changes animate its height and opacity.
 * On the development server ⇧A (or the older ⇧N) toggles it, like ⇧S and ⇧D for Settings and Design
 * mode, except while typing.
 */
function Announcement() {
  const language = useLanguage()
  const i18n = useI18n()
  const announcementText = useArea("announcements", announcementsSource)
  const message = () => designCopy("home.announcement", announcementCopy(announcements[0]))
  const item = () => announcements.find((entry) => announcementCopy(entry) === message())
  // The chosen announcement in this locale, with its link text; a custom Design mode message st"#;
