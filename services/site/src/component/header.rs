//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/header.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import logoLight from "../asset/logo-ornate-light.svg"
//   import logoDark from "../asset/logo-ornate-dark.svg"
//   import copyLogoLight from "../asset/lander/logo-light.svg"
//   import copyLogoDark from "../asset/lander/logo-dark.svg"
//   import copyWordmarkLight from "../asset/lander/wordmark-light.svg"
//   import copyWordmarkDark from "../asset/lander/wordmark-dark.svg"
//   import copyBrandAssetsLight from "../asset/lander/brand-assets-light.svg"
//   import copyBrandAssetsDark from "../asset/lander/brand-assets-dark.svg"
//   import copyLogoSvgLight from "../asset/lander/romacode-logo-light.svg"
//   import copyLogoSvgDark from "../asset/lander/romacode-logo-dark.svg"
//   import copyWordmarkSvgLight from "../asset/lander/romacode-wordmark-light.svg"
//   import copyWordmarkSvgDark from "../asset/lander/romacode-wordmark-dark.svg"
//   import { A, useNavigate } from "@solidjs/router"
//   import { createMemo, Match, Show, Switch } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { createEffect, onCleanup } from "solid-js"
//   import { config } from "~/config"
//   import { useI18n } from "~/context/i18n"
//   import { useLanguage } from "~/context/language"
//   import "./header-context-menu.css"
//   import { docsUrl } from "~/lib/docs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Header(_props: String /* { zen?: boolean; go?: boolean; hideGetStarted?: boolean } */) {
    // const navigate = useNavigate()
    //   const i18n = useI18n()
    //   const language = useLanguage()
    //
    //   const [store, setStore] = createStore({
    //     mobileMenuOpen: false,
    //     contextMenuOpen: false,
    //     contextMenuPosition: { x: 0, y: 0 },
    //   })
    //
    //   createEffect(() => {
    //     const handleClickOutside = () => {
    //       setStore("contextMenuOpen", false)
    //     }
    //
    //     const handleContextMenu = (event: MouseEvent) => {
    //       event.preventDefault()
    //       setStore("contextMenuOpen", false)
    //     }
    //
    //     const handleKeyDown = (event: KeyboardEvent) => {
    //       if (event.key === "Escape") {
    //         setStore("contextMenuOpen", false)
    //       }
    //     }
    //
    //     if (store.contextMenuOpen) {
    //       document.addEventListener("click", handleClickOutside)
    //       document.addEventListener("contextmenu", handleContextMenu)
    //       document.addEventListener("keydown", handleKeyDown)
    //       onCleanup(() => {
    //         document.removeEventListener("click", handleClickOutside)
    //         document.removeEventListener("contextmenu", handleContextMenu)
    //         document.removeEventListener("keydown", handleKeyDown)
    //       })
    //     }
    //   })
    //
    //   const handleLogoContextMenu = (event: MouseEvent) => {
    //     event.preventDefault()
    //     const logoElement = (event.currentTarget as HTMLElement).querySelector("a")
    //     if (logoElement) {
    //       const rect = logoElement.getBoundingClientRect()
    //       setStore("contextMenuPosition", {
    //         x: rect.left - 16,
    //         y: rect.bottom + 8,
    //       })
    //     }
    //     setStore("contextMenuOpen", true)
    //   }
    //
    //   const copyWordmarkToClipboard = async () => {
    //     try {
    //       const isDark = isDarkMode()
    //       const wordmarkSvgPath = isDark ? copyWordmarkSvgDark : copyWordmarkSvgLight
    //       const wordmarkSvg = await fetchSvgContent(wordmarkSvgPath)
    //       await navigator.clipboard.writeText(wordmarkSvg)
    //     } catch (err) {
    //       console.error("Failed to copy wordmark to clipboard:", err)
    //     }
    // // ... (truncated 189 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// SVG files for copying (separate from button icons)
// Replace these with your actual SVG files for copying












const isDarkMode = () => window.matchMedia("(prefers-color-scheme: dark)").matches

const fetchSvgContent = async (svgPath: string): Promise<string> => {
  try {
    const response = await fetch(svgPath)
    const svgText = await response.text()
    return svgText
  } catch (err) {
    console.error("Failed to fetch SVG content:", err)
    throw err
  }
}"#;
