//! Rust counterpart of the TypeScript module `romacode/packages/cli/script/app-assets.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import path from "node:path"
//   import { promisify } from "node:util"
//   import { brotliCompress, constants } from "node:zlib"
//   import { AppArchive } from "../src/app-archive"
//   import { collectFiles } from "./files"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn buildAppArchive(_channel: String, _version: String, _options: String /* { skipBuild?: boolean } */) {
    // if (options?.skipBuild) return AppArchive.encode([])
    //   const root = path.resolve(import.meta.dirname, "../../app")
    //   await $`bun run build`.cwd(root).env({
    //     ...process.env,
    //     ROMACODE_CHANNEL: channel,
    //     VITE_ROMACODE_SERVER_MODE: "origin",
    //     VITE_ROMACODE_VERSION: version,
    //   })
    //   return AppArchive.encode(
    //     await Promise.all(
    //       (await collectFiles(path.join(root, "dist")))
    //         .map((key) => key.replaceAll(path.sep, "/"))
    //         .filter((key) => !key.endsWith(".map"))
    //         .toSorted()
    //         .map(async (key) => {
    //           const body = Buffer.from(await Bun.file(path.join(root, "dist", key)).arrayBuffer())
    //           // Independent entries let the server materialize only assets the browser requests.
    //           return [key, await compress(body, channel)] as const
    //         }),
    //     ),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The assets compress once per release, so they take brotli's best quality: about 11% smaller than quality 6 for the
// web UI. Each runs on the thread pool, which keeps the build to about a minute. Beta builds on every push and only
// bundles the CLI into the desktop app, so it keeps quality 6, which takes a few seconds.
function compress(body: Buffer, channel: string) {
  return promisify(brotliCompress)(body, {
    params: {
      [constants.BROTLI_PARAM_QUALITY]: channel === "beta" ? 6 : 11,
      [constants.BROTLI_PARAM_SIZE_HINT]: body.length,
    },
  })
}"#;
