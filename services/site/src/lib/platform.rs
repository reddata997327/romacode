//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/platform.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { getRequestEvent, isServer } from "solid-js/web"
//   import { browserPlatform, platformFromUserAgent, platforms, type Platform } from "./user-agent"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const platformParam: &str = "_device";
pub const platformFrameAttribute: &str = "data-device-preview-os";
pub const devicePreviewOpenEvent: &str = "romacode-site-device-preview-open";
pub const devicePreviewFrame: &str = "data-device-preview-frame";
pub const inDevicePreview_SOURCE: &str = r#"() => !isServer && !!window.frameElement?.hasAttribute(devicePreviewFrame)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Platform | undefined).
pub fn requestPlatform() {
    // const override = platformOverride()
    //   if (override) return override
    //   const agent = isServer ? getRequestEvent()?.request.headers.get("user-agent") : navigator.userAgent
    //   return platformFromUserAgent(agent ?? "")
}
// Original TypeScript signature (returns Platform | undefined).
pub fn detectPlatform() {
    // if (isServer) return requestPlatform()
    //   return platformOverride() ?? browserPlatform()
}
pub fn isMobile(_platform: Platform) {
    // return platform === "ios" || platform === "android"
}
pub fn isApple(_platform: Platform) {
    // return platform === "macos" || platform === "ios"
}
pub fn parsePlatform(_value: String /* string | null */) {
    // return platforms.find((platform) => platform === value)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The visitor's platform, for OS-dependent copy (download buttons, install commands, ⌘ or Ctrl).
// Everything that changes by OS reads it from here, so the device preview's override reaches it.

/**
 * The device preview (component/site/device-preview.tsx) loads its frames with `?_device=<platform>`
 * so the server renders that platform's copy, and marks each frame with the attribute below, which
 * the page inside reads on the client (also after it changes page, when the URL no longer has the
 * parameter). Like the preview, they work on the development server only.
 */
/** Dispatched on the document to open the device preview, such as from Settings or the search. */
/** The attribute on the device preview's frames, so the page inside knows it is a preview. */
/** True on the page shown inside the device preview, which must not open a preview of its own. */
/**
 * The platform for the first render, on the server and in hydration: the device preview's choice,
 * else the user agent.
 */


/** The platform once mounted, when the browser can say more than its user agent. */


/** Phones and tablets: they get the mobile app's button, and every desktop build as a file. */


/** Apple platforms show ⌘ for shortcuts, the rest Ctrl. */




function platformOverride(): Platform | undefined {
  // The device preview is a development tool, so production never overrides the platform.
  if (!import.meta.env.DEV) return
  if (isServer) {
    const request = getRequestEvent()?.request
    if (!request) return
    return parsePlatform(new URL(request.url).searchParams.get(platformParam))
  }
  const frame = window.frameElement?.getAttribute(platformFrameAttribute)
  if (frame) return parsePlatform(frame)
  return parsePlatform(new URLSearchParams(location.search).get(platformParam))
}"#;
