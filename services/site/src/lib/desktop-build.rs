//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/desktop-build.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DownloadPlatform } from "~/routes/download/types"
//   import type { Platform } from "~/lib/user-agent"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type OS = String /* "macOS" | "Windows" | "Linux" | null */; // original: type OS = "macOS" | "Windows" | "Linux" | null
// Original TypeScript signature (returns OS).
pub fn desktopOS(_platform: Platform) {
    // if (platform === "macos") return "macOS"
    //   if (platform === "windows") return "Windows"
    //   if (platform === "linux") return "Linux"
    //   return null
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DesktopAssetsItem {
    pub darwin_aarch64_dmg: String,
    pub darwin_x64_dmg: String,
    pub windows_aarch64_nsis: String,
    pub windows_x64_nsis: String,
    pub linux_x64_deb: String,
    pub linux_aarch64_deb: String,
    pub linux_x64_rpm: String,
    pub linux_aarch64_rpm: String,
    pub linux_x64_appimage: String,
    pub linux_aarch64_appimage: String,
}

pub fn desktopAssets() -> Vec<DesktopAssetsItem> {
    vec![
        DesktopAssetsItem { darwin_aarch64_dmg: "romacode-desktop-mac-arm64.dmg", darwin_x64_dmg: "romacode-desktop-mac-x64.dmg", windows_aarch64_nsis: "romacode-desktop-win-arm64.exe", windows_x64_nsis: "romacode-desktop-win-x64.exe", linux_x64_deb: "romacode-desktop-linux-amd64.deb", linux_aarch64_deb: "romacode-desktop-linux-arm64.deb", linux_x64_rpm: "romacode-desktop-linux-x86_64.rpm", linux_aarch64_rpm: "romacode-desktop-linux-aarch64.rpm", linux_x64_appimage: "romacode-desktop-linux-x86_64.AppImage", linux_aarch64_appimage: "romacode-desktop-linux-arm64.AppImage" },
    ]
}
pub const updateApi: &str = "https://github.com/reddata997327/romacode/update/api";
pub fn getDownloadHref(_platform: DownloadPlatform, _channel: String /* "latest" | "beta" = "latest" */) {
    // return `${updateApi}/${channel}/desktop/romacode/${desktopAssets[platform]}`
}
pub fn desktopBuild(_os: OS) {
    // const known = builds.get(os)
    //   if (known) return known
    //   const found = detectBuild(os)
    //   builds.set(os, found)
    //   return found
}
// Original TypeScript signature (async in the original, returns Promise<DownloadPlatform | undefined>).
pub fn desktopDownload(_os: OS) {
    // const build = await desktopBuild(os)
    //   if (build || os !== "Linux") return build
    //   if ((await clientArchitecture()) === "arm" || /aarch64|arm64/i.test(navigator.platform)) return "linux-aarch64-deb"
    //   return
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The desktop builds' files, and which one this computer needs, with no framework code, so the
// static pages' script finds the build too. lib/download.ts adds the visitor's OS.

/** Phones and tablets can't install the desktop app. */


/** Each desktop build's file in the update API's release metadata. */
/**
 * The update API (services/update). Always production's: there is one release service, and it has
 * no route on dev.github.com/reddata997327/romacode.
 */
/**
 * A desktop build's download: the update API answers it with a 302 to the file in the files bucket.
 * Absolute, so never pass it through `route()`.
 */


/**
 * The exact desktop build for this computer (on `os`), when the browser can tell: the Mac's chip (Chromium's
 * client hints, else the WebGL renderer in Safari and Firefox, whose user agent always says "Intel
 * Mac"), and the Windows build (ARM64 when the client hints say so, else x64). Nothing when it can't
 * tell (Linux .deb, .rpm or AppImage, an unknown Mac), so no list marks two builds as this computer.
 * Asked once per page.
 */


const builds = new Map<OS, Promise<DownloadPlatform | undefined>>()

async function detectBuild(os: OS): Promise<DownloadPlatform | undefined> {
  if (os === "Windows") return (await clientArchitecture()) === "arm" ? "windows-aarch64-nsis" : "windows-x64-nsis"
  if (os !== "macOS") return
  const architecture = await clientArchitecture()
  if (architecture === "arm") return "darwin-aarch64-dmg"
  if (architecture === "x86") return "darwin-x64-dmg"
  const renderer = webglRenderer()
  if (/apple (m\d|gpu)/i.test(renderer)) return "darwin-aarch64-dmg"
  if (/intel|amd|radeon/i.test(renderer)) return "darwin-x64-dmg"
  return
}

/**
 * The build a Download button starts: the exact build when known, else on an ARM64 Linux computer
 * the ARM64 .deb (getDownloadPlatform gives the x64 .deb to the rest).
 */


async function clientArchitecture() {
  const data = (
    navigator as Navigator & {
      userAgentData?: { getHighEntropyValues: (hints: string[]) => Promise<{ architecture?: string }> }
    }
  ).userAgentData
  if (!data) return
  return data
    .getHighEntropyValues(["architecture"])
    .then((values) => values.architecture)
    .catch(() => undefined)
}

function webglRenderer() {
  const gl = document.createElement("canvas").getContext("webgl")
  if (!gl) return ""
  const info = gl.getExtension("WEBGL_debug_renderer_info")
  const renderer = String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER) ?? "")
  // Browsers allow only a few live WebGL contexts per page: give this one back.
  gl.getExtension("WEBGL_lose_context")?.loseContext()
  return renderer
}"#;
