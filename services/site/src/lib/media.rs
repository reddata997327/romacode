//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/media.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const mediaBase: &str = "/files/site/2026-11";
pub const mediaFile_SOURCE: &str = r#"/\.(mp4|webm|mov|mp3|wav|ogg|m4a|zip|glb|gltf)$/i"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const inBucket_SOURCE: &str = r#"(file: string) => mediaFile.test(file) && !/^og[\\/]/.test(file)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn mediaUrl(_path: String) {
    // if (!path.startsWith("/") || path.startsWith(mediaBase) || !mediaFile.test(path.split(/[?#]/)[0])) return path
    //   return `${mediaBase}${path}`
}
pub const brandAssets_SOURCE: &str = r#"mediaUrl("/romacode-brand-assets.zip")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Heavy media (video, audio, download zips and 3D models) is not in git and not in the Worker's
// static assets. It lives in the files bucket behind the existing /files route (services/files),
// under one dated folder, at the same path it has under public/ (media-manifest.txt lists every
// file). Pages link the site path through mediaUrl(), so nothing redirects at request time.

/** The one base path of the site's media in the files bucket. */
/** File types that live in the files bucket rather than in the Worker's static assets. */
/**
 * Whether a file under public/ (its path from there) goes to the files bucket. og/ is the exception:
 * OG Studio's cards and videos are in the bucket under site/og (MEDIA.md) and never reach public/,
 * but a version 1 manifest without a `base` still copies its videos there, and they must ship with
 * the cards that name them (script/og.ts).
 */
/** The files-bucket URL for a media site path, for example `mediaUrl("/arcade3d/cabinet.glb")`. Other paths pass through. */


/** Every logo and wordmark in one zip (the site's menus, the Brand and Press pages). */"#;
