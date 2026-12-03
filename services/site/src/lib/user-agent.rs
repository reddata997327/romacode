//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/user-agent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const platforms: Vec<&str> = vec!["ios", "android", "macos", "windows", "linux"];
pub type Platform = String /* (typeof platforms)[number] */; // original: type Platform = (typeof platforms)[number]
// Original TypeScript signature (returns Platform | undefined).
pub fn platformFromUserAgent(_userAgent: String) {
    // const agent = userAgent.toLowerCase()
    //   // iPhone and iPad user agents mention "Mac OS X", Android ones "Linux".
    //   if (/iphone|ipad|ipod/.test(agent)) return "ios"
    //   if (agent.includes("android")) return "android"
    //   if (agent.includes("mac")) return "macos"
    //   if (agent.includes("win")) return "windows"
    //   if (agent.includes("linux")) return "linux"
}
// Original TypeScript signature (returns Platform | undefined).
pub fn browserPlatform() {
    // // iPadOS Safari reports a Mac platform and user agent, but has a touch screen.
    //   if (navigator.platform.toLowerCase().includes("mac") && navigator.maxTouchPoints > 1) return "ios"
    //   return platformFromUserAgent(navigator.userAgent)
}
pub fn touchDevice(_platform: Platform) {
    // return platform === "ios" || platform === "android" || matchMedia("(hover: none) and (pointer: coarse)").matches
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The visitor's platform from what the browser says, with no framework code, so the static pages'
// script (src/client) can read it too. lib/platform.ts adds the server's view and the device preview's
// override, and is what the app reads.

/** The platform from a user agent alone, so the server and the first client render agree. */


/** The platform the browser reports, which can say more than its user agent. */


/** Touch phones and tablets, which get bottom sheets: the platform, or no hover and a coarse pointer. */"#;
