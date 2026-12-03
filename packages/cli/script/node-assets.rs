//! Rust counterpart of the TypeScript module `romacode/packages/cli/script/node-assets.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createHash } from "node:crypto"
//   import { copyFile, mkdir, readFile, stat } from "node:fs/promises"
//   import path from "node:path"
//   import { fileURLToPath } from "node:url"
//   import { getNodeAssets } from "@opentui/core/node-assets"
//   import { attentionSoundAssets, type NodeTarget, photonWasmAsset } from "../src/node/target"
//   import { collectFiles } from "./files"
//   import { resolveRomacodePty } from "./romacode-pty"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeAsset {
    pub key: String,
    pub source: String,
}
// Original TypeScript signature (async in the original).
pub fn collectNodeAssets(_target: NodeTarget) {
    // const romacodePty = await resolveRomacodePty({
    //     platform: target.platform,
    //     arch: target.arch,
    //     ...(target.platform === "linux" ? { libc: "glibc" as const } : {}),
    //   })
    //   const ptyEntry = fileURLToPath(import.meta.resolve(target.nodePtyPackage))
    //   const ptyRoot = path.resolve(path.dirname(ptyEntry), "..")
    //   const assets: NodeAsset[] = [
    //     ...getNodeAssets({
    //       platform: target.platform,
    //       arch: target.arch,
    //       ...(target.platform === "linux" ? { libc: "glibc" as const } : {}),
    //     }),
    //     { key: target.parcelWatcherAsset, source: fileURLToPath(import.meta.resolve(target.parcelWatcherPackage)) },
    //     { key: target.fffAsset, source: fileURLToPath(import.meta.resolve(target.fffPackage)) },
    //     { key: target.fffFfiAsset, source: fileURLToPath(import.meta.resolve(target.fffFfiPackage)) },
    //     {
    //       key: photonWasmAsset,
    //       source: fileURLToPath(import.meta.resolve(photonWasmAsset)),
    //     },
    //     ...attentionSoundAssets.map((key) => ({
    //       key,
    //       source: path.resolve(dir, "../ui/src/assets/audio", path.basename(key)),
    //     })),
    //     ...(romacodePty && target.romacodePtyAsset ? [{ key: target.romacodePtyAsset, source: romacodePty.source }] : []),
    //     ...(await collectFiles(ptyRoot))
    //       .filter((relative) => !relative.endsWith(".map") && !relative.endsWith(".pdb"))
    //       .map((relative) => ({
    //         key: `${target.nodePtyPackage}/${relative}`,
    //         source: path.join(ptyRoot, relative),
    //       })),
    //   ]
    //   const unique = [...new Map(assets.map((asset) => [asset.key, asset])).values()]
    //   await Promise.all(unique.map((asset) => stat(asset.source)))
    //   return unique
}
// Original TypeScript signature (async in the original).
pub fn hashNodeAssets(_assets: Vec<String /* readonly NodeAsset */>) {
    // const hash = createHash("sha256")
    //   for (const asset of assets.toSorted((left, right) => left.key.localeCompare(right.key))) {
    //     hash.update(asset.key)
    //     hash.update(await readFile(asset.source))
    //   }
    //   return hash.digest("hex").slice(0, 16)
}
// Original TypeScript signature (async in the original).
pub fn copyNodeAssets(_assets: Vec<String /* readonly NodeAsset */>) {
    // const root = path.join(dir, "dist-node", "assets")
    //   await Promise.all(
    //     assets.map(async (asset) => {
    //       const target = path.join(root, asset.key)
    //       await mkdir(path.dirname(target), { recursive: true })
    //       await copyFile(asset.source, target)
    //     }),
    //   )
}
// Original TypeScript signature (async in the original).
pub fn seaAssetMap() {
    // const root = path.join(dir, "dist-node", "assets")
    //   return Object.fromEntries(
    //     (await collectFiles(root)).map((key) => [key.replaceAll(path.sep, "/"), path.join(root, key)]),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const dir = path.resolve(import.meta.dirname, "..")

// Bun's compiler discovers file imports and embeds them in its virtual filesystem. Vite only bundles the JavaScript
// portion of the Node executable, while SEA embeds only the assets explicitly listed in its build configuration.
// Collect and stage those files under stable keys so the SEA prelude can extract them to real paths at startup;
// native addons, helper executables, and other path-based consumers cannot use assets directly from SEA memory."#;
