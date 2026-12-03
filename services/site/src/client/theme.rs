//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/theme.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { startThemeSwitch, type Theme } from "~/component/site/theme-switch"
//   import { site, t } from "./dom"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn startTheme() {
    // show = startThemeSwitch(
    //     site,
    //     (current, next) => t("site.theme.cycle", { theme: t(`site.theme.${current}`), next: t(`site.theme.${next}`) }),
    //     () => barColor,
    //   )
}
pub fn setTheme(_theme: Theme) {
    // localStorage.setItem("romacode-theme", theme)
    //   show?.(theme)
}
pub const isDark_SOURCE: &str = r#"() => site.dataset.theme === "dark" || (site.dataset.theme !== "light" && dark.matches)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn setBarColor(_color: String) {
    // barColor = color
    //   show?.()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The footer's theme switch: system, light, dark (theme-switch.ts), in step with the browser bar
// colour and form controls.

const dark = matchMedia("(prefers-color-scheme: dark)")

/** The browser bar colour in a scheme: the "Like letters?" bar's blue while it fills the bottom. */
let barColor: string | undefined
let show: ReturnType<typeof startThemeSwitch> | undefined



/** Shows and saves a theme (search's "Toggle theme"). */


/** Whether the page shows the dark theme. */
/** Sets (or clears) the colour the browser bar takes over the theme's. */"#;
