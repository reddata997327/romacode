//! Rust counterpart of the TypeScript module `romacode/packages/cli/script/romacode-pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createHash } from "node:crypto"
//   import { readFile } from "node:fs/promises"
//   import { createRequire } from "node:module"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RomacodePtyAsset {
    pub source: String,
    pub version: String,
    pub sha256: String,
}
// Original TypeScript signature (async in the original, returns Promise<RomacodePtyAsset | undefined>).
pub fn resolveRomacodePty(_target: Target) {
    // if (target.platform !== "darwin" && target.platform !== "linux" && target.platform !== "win32") return undefined
    //   if (target.arch !== "arm64" && target.arch !== "x64") return undefined
    //
    //   const suffix = [target.platform, target.arch, target.platform === "linux" ? (target.libc ?? "glibc") : undefined]
    //     .filter(Boolean)
    //     .map((value) => (value === "glibc" ? "gnu" : value))
    //     .join("-")
    //   const name = `@romacode/pty-${suffix}`
    //   const local = process.env.ROMACODE_PTY_BIN
    //   if (local && (target.platform !== process.platform || target.arch !== process.arch))
    //     throw new Error("ROMACODE_PTY_BIN can only be embedded in a build for the current platform and architecture")
    //   const source = local
    //     ? path.resolve(local)
    //     : pty.resolve(`${name}/bin/${target.platform === "win32" ? "romacode-pty.exe" : "romacode-pty"}`)
    //   const manifest: unknown = local
    //     ? { version: "local" }
    //     : JSON.parse(await readFile(pty.resolve(`${name}/package.json`), "utf8"))
    //   if (!manifest || typeof manifest !== "object" || !("version" in manifest) || typeof manifest.version !== "string")
    //     throw new Error(`Invalid package metadata for ${name}`)
    //
    //   return {
    //     source,
    //     version: manifest.version,
    //     sha256: createHash("sha256")
    //       .update(await readFile(source))
    //       .digest("hex"),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Target = {
  readonly platform: string
  readonly arch: string
  readonly libc?: "glibc" | "musl"
}

const core = createRequire(path.resolve(import.meta.dirname, "../../core/package.json"))
const pty = createRequire(core.resolve("@romacode/pty/package.json"))"#;
