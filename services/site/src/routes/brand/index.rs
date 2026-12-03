//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/brand/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Marked } from "~/component/site/marked"
//   import { onCloseMenus } from "~/component/site/menu-open"
//   import "./index.css"
//   import { Title, Meta } from "@solidjs/meta"
//   import {
//   import { LocaleLinks } from "~/component/locale-links"
//   import { ShareMeta } from "~/component/share-meta"
//   import { ogImage } from "~/lib/og"
//   import { breadcrumbData, JsonLd } from "~/component/structured-data"
//   import { useLanguage } from "~/context/language"
//   import { englishText, localize } from "~/i18n/content"
//   import { sentenceGap } from "~/i18n/rich"
//   import { brandSource } from "~/i18n/content/areas/brand"
//   import { Site } from "~/component/site/site"
//   import { useI18n } from "~/context/i18n"
//   import {
//   import { useMarkdown, useMarkdownSource } from "~/component/site/use-markdown"
//   import { siteSettings } from "~/component/site/settings"
//   import { ContentsMenu, OnThisPage, SectionHeading, slug } from "~/component/site/on-this-page"
//   import { PageTitle } from "~/component/site/sticky-title"
//   import { AgentRulesButton } from "~/component/site/agent-rules-button"
//   import { inlineKey } from "~/lib/direction"
//   import { placeMenu } from "~/component/site/place-menu"
//   import { fitDrawings, snapLogos, startDrawings } from "~/component/site/brand-drawings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Brand() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const [copied, setCopied] = createSignal<string>()
    //   const content = createMemo(() => localize(language.locale(), "brand", brandContent(i18n.t)))
    //   // Heading ids stay English in every locale, so links to /brand#naming keep working.
    //   const english = createMemo(() => englishText(content(), brandSource))
    //   const anchor = (text: string) => slug(english().get(text) ?? text)
    //   const lower = (text: string) => (language.locale() === "en" ? text.toLowerCase() : text)
    //   // A tone ("light", "dark") in the page's language, lower case in English as in a sentence.
    //   const tone = (value: string) => lower(themeName(value))
    //   const themeName = (value: string) => i18n.t(value === "dark" ? "site.theme.dark" : "site.theme.light")
    //   const markdown = useMarkdown("/brand", brandMarkdown)
    //   const rules = useMarkdownSource("/brand", brandMarkdown)
    //
    //   // The sections in page order, for the "Contents" list.
    //   const sections = createMemo(() =>
    //     [
    //       content().naming.title,
    //       ...content().families.map((family) => family.title),
    //       content().variants.title,
    //       content().colors.title,
    //       content().usage.title,
    //       content().donts.title,
    //       content().integrations.title,
    //       content().trademarks.title,
    //     ].map((title) => ({ id: anchor(title), title })),
    //   )
    //
    //   // Translated labels change length: refit the drawings around them once the new text has rendered.
    //   createEffect(on(language.locale, () => requestAnimationFrame(() => (fitDrawings(), snapLogos())), { defer: true }))
    //
    //   onMount(() => {
    //     onCleanup(startDrawings())
    //     // The animated stroke diagram plays once, when it first comes into view.
    //     const play = new IntersectionObserver(
    //       (entries) => {
    //         entries
    //           .filter((entry) => entry.isIntersecting)
    //           .forEach((entry) => {
    //             ;(entry.target as HTMLElement).dataset.play = ""
    //             play.unobserve(entry.target)
    //           })
    //       },
    //       { threshold: 0.6 },
    //     )
    //     document.querySelectorAll('[data-component="stroke-diagram"]').forEach((element) => play.observe(element))
    //     onCleanup(() => play.disconnect())
    //   })
    //
    //   /** Copies text, or the text a URL serves, and marks `key` as copied for a moment. * /
    //   const copy = (key: string, value: string | { url: string }) => {
    //     // A promised ClipboardItem keeps the click's user activation while the file loads (Safari needs it).
    //     void (typeof value === "string"
    //       ? navigator.clipboard.writeText(value)
    //       : navigator.clipboard.write([
    //           new ClipboardItem({
    //             "text/plain": fetch(value.url)
    //               .then((response) => response.text())
    //               .then((text) => new Blob([text], { type: "text/plain" })),
    //           }),
    // // ... (truncated 3 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A section or sub-section heading: a plain title that copies its section's address when clicked. */
  const Heading = (props: { level: 2 | 3; id: string; children: string; label?: boolean }) => (
    <SectionHeading level={props.level} id={props.id} title={props.children} label={props.label} />
  )

  /** A square icon button next to Download: the copy icon turns into a check. */
  // `detail` names the asset ("the logo (light)"); `of` reads "Copy SVG of the logo", else "… for the logo".
  // `url`, the file it copies, is for the static page's script (src/client/islands/brand.ts).
  const CopyButton = (props: {
    label: string
    detail: string
    of?: boolean
    url?: string
    done: boolean
    onClick: () => void
  }) => (
    <button
      type="button"
      data-component="site-button"
      data-variant="neutral"
      data-slot="copy-square"
      data-url={props.url}
      data-tip={props.label}
      data-tip-align="center"
      aria-label={i18n.t(props.of ? "brand.ui.actionOf" : "brand.ui.actionFor", {
        label: props.label,
        detail: props.detail,
      })}
      onClick={() => props.onClick()}
    >
      {props.done ? <CheckIcon /> : <CopyIcon />}
    </button>
  )

  /**
   * An asset's downloads and Copy SVG, in the style from Settings › Brand asset actions. Every asset
   * (logos, wordmarks, avatars, the badge) gets the same treatment; avatars have two PNG sizes and no
   * SVG. Copying shows a check and is announced.
   */
  const Actions = (props: { actions: AssetAction[]; detail: string }) => {
    const copyKey = (action: AssetAction) => `copy:${action.href}`
    const run = (action: AssetAction) => copy(copyKey(action), { url: action.href })
    const done = (action: AssetAction) => action.copy && copied() === copyKey(action)
    const live = () => (props.actions.some(done) ? i18n.t("site.action.copied") : "")
    const style = () => siteSettings.brandAssetActions
    // Plain strings for the label and tooltip: reading a JSX prop twice would build it twice and break
    // hydration.
    const Item = (item: { action: AssetAction; class?: string; icon?: JSX.Element; label?: string; tip?: string }) =>
      item.action.copy ? (
        <button
          type="button"
          data-component={item.class}
          data-variant={item.class ? "neutral" : undefined}
          data-tip={item.tip}
          data-tip-align={item.tip ? "center" : undefined}
          aria-label={i18n.t("brand.ui.actionFor", { label: item.action.label, detail: props.detail })}
          onClick={() => run(item.action)}
        >
          {item.label}
          {done(item.action) ? <CheckIcon /> : item.icon}
        </button>
      ) : (
        <a
          href={item.action.href}
          download={item.action.download}
          data-component={item.class}
          data-variant={item.class ? "neutral" : undefined}
          data-tip={item.tip}
          data-tip-align={item.tip ? "center" : undefined}
          aria-label={i18n.t("brand.ui.downloadItem", { label: item.action.label, detail: props.detail })}
        >
          {item.label}
          {item.icon}
        </a>
      )
    // In development every style is in the markup and CSS shows the chosen one (data-style), so the
    // server's default and the saved setting hydrate the same nodes; production has only the default.
    const copyAction = props.actions.find((action) => action.copy)
    return (
      <div data-slot="actions" data-style={style()} data-design="brandAssetActions">
        <Show when={import.meta.env.DEV || siteSettings.brandAssetActions === "menu copy"}>
          <div data-variant="menu copy">
            <AssetMenu
              actions={props.actions.filter((action) => !action.copy)}
              detail={props.detail}
              done={done}
              run={run}
            />
            {copyAction ? (
              <CopyButton
                label={copyAction.label}
                detail={props.detail}
                of
                url={copyAction.href}
                done={done(copyAction) ?? false}
                onClick={() => run(copyAction)}
              />
            ) : null}
          </div>
        </Show>
        <Show when={import.meta.env.DEV || siteSettings.brandAssetActions === "menu"}>
          <div data-variant="menu">
            <AssetMenu actions={props.actions} detail={props.detail} done={done} run={run} />
          </div>
        </Show>
        <Show when={import.meta.env.DEV || siteSettings.brandAssetActions === "split"}>
          <div data-variant="split">
            <Item
              action={props.actions[0]}
              class="site-button"
              label={i18n.t("download.action.download")}
              tip={i18n.t("brand.ui.downloadLabel", { label: props.actions[0].label })}
            />
            <AssetMenu actions={props.actions.slice(1)} detail={props.detail} done={done} run={run} chevronOnly />
          </div>
        </Show>
        <Show when={import.meta.env.DEV || siteSettings.brandAssetActions === "icons"}>
          <div data-variant="icons">
            <For each={props.actions}>
              {(action) => (
                <Item
                  action={action}
                  class="site-button"
                  icon={action.copy ? <CopyIcon /> : action.label.includes("SVG") ? <VectorIcon /> : <ImageIcon />}
                  tip={action.copy ? action.label : i18n.t("brand.ui.downloadLabel", { label: action.label })}
                />
              )}
            </For>
          </div>
        </Show>
        <Show when={import.meta.env.DEV || siteSettings.brandAssetActions === "text links"}>
          <div data-variant="text links">
            <span data-slot="links">
              <For each={props.actions}>
                {(action, index) => (
                  <>
                    {index() > 0 ? <span aria-hidden="true"> · </span> : null}
                    <Item action={action} label={done(ac"#;
