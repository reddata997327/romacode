//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/download.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DownloadPlatform } from "~/routes/download/types"
//   import type { Key } from "~/i18n"
//   import { detectPlatform, requestPlatform } from "~/lib/platform"
//   import { desktopBuild, desktopDownload, desktopOS, type OS } from "~/lib/desktop-build"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns OS).
pub fn detectOS() {
    // if (typeof navigator === "undefined") return null
    //   return desktopOS(detectPlatform())
}
// Original TypeScript signature (returns OS).
pub fn requestOS() {
    // return desktopOS(requestPlatform())
}
// Original TypeScript signature (returns DownloadPlatform).
pub fn getDownloadPlatform(_os: OS) {
    // switch (os) {
    //     case "macOS":
    //       return "darwin-aarch64-dmg"
    //     case "Windows":
    //       return "windows-x64-nsis"
    //     case "Linux":
    //       return "linux-x64-deb"
    //     default:
    //       return "darwin-aarch64-dmg"
    //   }
}
pub const detectDesktopBuild_SOURCE: &str = r#"() => desktopBuild(detectOS())"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const detectDesktopDownload_SOURCE: &str = r#"() => desktopDownload(detectOS())"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DesktopBuildsItem {
    pub platform: String,
    pub label: String,
    pub id: String,
}

pub fn desktopBuilds() -> Vec<DesktopBuildsItem> {
    vec![
        DesktopBuildsItem { platform: "macOS", label: "download.platform.macosAppleSilicon", id: "darwin-aarch64-dmg" },
        DesktopBuildsItem { platform: "macOS", label: "download.platform.macosIntel", id: "darwin-x64-dmg" },
        DesktopBuildsItem { platform: "Windows", label: "download.platform.windowsX64", id: "windows-x64-nsis" },
        DesktopBuildsItem { platform: "Windows", label: "download.platform.windowsArm64", id: "windows-aarch64-nsis" },
        DesktopBuildsItem { platform: "Linux", label: "download.platform.linuxDebX64", id: "linux-x64-deb" },
        DesktopBuildsItem { platform: "Linux", label: "download.platform.linuxDebArm64", id: "linux-aarch64-deb" },
        DesktopBuildsItem { platform: "Linux", label: "download.platform.linuxRpmX64", id: "linux-x64-rpm" },
        DesktopBuildsItem { platform: "Linux", label: "download.platform.linuxRpmArm64", id: "linux-aarch64-rpm" },
        DesktopBuildsItem { platform: "Linux", label: "download.platform.linuxAppImageX64", id: "linux-x64-appimage" },
        DesktopBuildsItem { platform: "Linux", label: "download.platform.linuxAppImageArm64", id: "linux-aarch64-appimage" },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The desktop OS once mounted (detectPlatform); null for phones, tablets and unknown systems. */


/** The desktop OS for the first render (requestPlatform), so the server and hydration agree. */




/** The exact desktop build for this computer, when the browser can tell (desktop-build.ts). */
/** The build a Download button starts (desktop-build.ts). */
/** The desktop builds, in order. */
 label: Key; id: DownloadPlatform }[]"#;
