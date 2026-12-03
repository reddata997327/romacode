//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/node/target.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type NodeTarget = String /* ReturnType<typeof nodeTarget> */; // original: type NodeTarget = ReturnType<typeof nodeTarget>
pub fn nodeTarget(_platform: String, _arch: String) {
    // if (!platforms.includes(platform as (typeof platforms)[number]) || (arch !== "arm64" && arch !== "x64")) {
    //     throw new Error(`Unsupported Node executable target: ${platform}-${arch}`)
    //   }
    //
    //   const targetPlatform = platform as (typeof platforms)[number]
    //   const targetArch = arch as "arm64" | "x64"
    //   const nodePtyPackage = `@lydell/node-pty-${targetPlatform}-${targetArch}`
    //   const parcelWatcherPackage = `@parcel/watcher-${targetPlatform}-${targetArch}${targetPlatform === "linux" ? "-glibc" : ""}`
    //   const fffPackage = `@ff-labs/fff-bin-${targetPlatform}-${targetArch}${targetPlatform === "linux" ? "-gnu" : ""}`
    //   const fffFfiPackage = `@yuuang/ffi-rs-${targetPlatform}-${targetArch}${targetPlatform === "linux" ? "-gnu" : targetPlatform === "win32" ? "-msvc" : ""}`
    //   const romacodePtyAsset = targetPlatform === "win32" ? "romacode-pty/romacode-pty.exe" : "romacode-pty/romacode-pty"
    //
    //   return {
    //     platform: targetPlatform,
    //     arch: targetArch,
    //     nodePtyPackage,
    //     nodePtyEntryAsset: `${nodePtyPackage}/lib/index.js`,
    //     parcelWatcherPackage,
    //     parcelWatcherAsset: `${parcelWatcherPackage}/watcher.node`,
    //     fffPackage,
    //     fffAsset: `${fffPackage}/${targetPlatform === "darwin" ? "libfff_c.dylib" : targetPlatform === "win32" ? "fff_c.dll" : "libfff_c.so"}`,
    //     fffFfiPackage,
    //     fffFfiAsset: `${fffFfiPackage}/ffi-rs.${targetPlatform}-${targetArch}${targetPlatform === "linux" ? "-gnu" : targetPlatform === "win32" ? "-msvc" : ""}.node`,
    //     romacodePtyAsset,
    //   }
}
pub const photonWasmAsset: &str = "@silvia-odwyer/photon-node/photon_rs_bg.wasm";
pub const nodeExecArgv: Vec<&str> = vec!["--experimental-ffi", "--use-system-ca", "--disable-warning=ExperimentalWarning"];
pub const attentionSoundAssets: Vec<&str> = vec!["@romacode/ui/audio/bip-bop-01.mp3", "@romacode/ui/audio/bip-bop-03.mp3", "@romacode/ui/audio/staplebops-06.mp3", "@romacode/ui/audio/nope-03.mp3", "@romacode/ui/audio/yup-01.mp3"];

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const platforms = ["darwin", "linux", "win32"] as const"#;
