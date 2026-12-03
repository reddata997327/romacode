//! Rust counterpart of the TypeScript module `romacode/services/site/script/capture-assets.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { mkdir, rm } from "node:fs/promises"
//   import path from "node:path"
//   import { parseArgs } from "node:util"
//   import { prompt, startStubModel } from "./assets/stub-model"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Captures the official product screenshots from the real product with demo data, in light and dark,
// at 2x, and writes a manifest (Romacode version, date, size and hash of each file) next to them.
// See script/assets/README.md. Run from packages/console/app:
//   bun script/capture-assets.ts [--out ../../../../fresh-assets] [--surface terminal] [--surface terminal-film]
// Needs: romacode (or ROMACODE_BIN), vhs, bun, git, zip. Only the terminal surfaces are automated so far.
// Track the TUI on dev: ROMACODE_BIN=<a build of origin/dev's packages/cli> (bun run script/build.ts
// --single), plus --experiment for any TUI design behind a flag there.
// terminal-film records the same run as video at the product video sizes, with a fixed frame (no camera),
// for the locked-off product video cuts (see product-videos/cinematic next to the checkout).





const args = parseArgs({
  options: {
    // Outside the repo and outside the temp folder (a reboot wipes it): fresh-assets/ next to the checkout.
    out: {
      type: "string",
      default: process.env.FRESH_ASSETS_DIR ?? path.join(import.meta.dir, "../../../../../fresh-assets"),
    },
    surface: { type: "string", multiple: true, default: ["terminal"] },
    // An installed family. OpenMono Nerd is the terminal one: it has the symbols the TUI draws, each one cell wide
    // (in OpenMono the arrows and the ellipsis take two cells, and the status marks come from another font). VHS
    // draws each cell on its own, so no family shows code ligatures.
    font: { type: "string", default: process.env.CAPTURE_FONT ?? "OpenMono Nerd" },
    // TUI experiments to turn on in the capture's cli.json, e.g. --experiment new-designs (the
    // muted-blue dialogs with the left key line on dev).
    experiment: { type: "string", multiple: true, default: [] },
    // The TUI theme. "romacode2" is the new-designs theme (offered only with that experiment on).
    theme: { type: "string", default: "romacode" },
  },
}).values
const out = path.resolve(args.out)
const romacode = process.env.ROMACODE_BIN ?? "romacode"
const modes = ["dark", "light"] as const

// Logical window 1600x1000, rendered at 2x.
const size = { width: 1600, height: 1000, scale: 2, fontSize: 20 }

const surfaces: Record<string, () => Promise<Asset[]>> = {
  terminal: captureTerminal,
  "terminal-film": captureTerminalFilm,
}

// The product video slots: carousel card (4:5), product hero (16:9) and feature clip (16:10), each
// with a font size that reads at the size the slot is shown.
const films = [
  { id: "portrait", width: 1080, height: 1350, fontSize: 30 },
  { id: "landscape", width: 1920, height: 1080, fontSize: 30 },
  { id: "feature", width: 1600, height: 1000, fontSize: 26 },
]

type Asset = { surface: string; id: string; mode: string; file: string; width?: number; height?: number }

await mkdir(out, { recursive: true })
const version = (await $`${romacode} --version`.text()).trim().replace(/^romacode\s+/, "")
const assets = (
  await Array.fromAsync(args.surface, (surface) => {
    const capture = surfaces[surface]
    if (!capture) throw new Error(`No capture for surface "${surface}" yet. See script/assets/README.md.`)
    return capture()
  })
).flat()

const manifest = {
  schema: 1,
  romacodeVersion: version.replace(/^v/, ""),
  capturedAt: new Date().toISOString(),
  generator: {
    script: "packages/console/app/script/capture-assets.ts",
    commit: (await $`git rev-parse --short HEAD`.nothrow().text()).trim(),
    vhs: (await $`vhs --version`.nothrow().text()).trim(),
  },
  window: size,
  assets: await Promise.all(
    assets.map(async (asset) => {
      const file = Bun.file(path.join(out, asset.file))
      const bytes = await file.bytes()
      // PNG IHDR: width and height are big-endian at bytes 16 and 20. Films carry their own size.
      const header = new DataView(bytes.buffer)
      const png = asset.file.endsWith(".png")
      return {
        ...asset,
        width: png ? header.getUint32(16) : asset.width,
        height: png ? header.getUint32(20) : asset.height,
        bytes: file.size,
        sha256: new Bun.CryptoHasher("sha256").update(bytes).digest("hex"),
      }
    }),
  ),
}
await Bun.write(path.join(out, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n")
await Promise.all(
  args.surface.map(async (surface) => {
    await rm(path.join(out, `romacode-${surface}-screenshots.zip`), { force: true })
    if (surface === "terminal-film") return
    await $`zip -q -X -j romacode-${surface}-screenshots.zip ${surface}/*.png manifest.json`.cwd(out)
  }),
)
console.log(`Captured ${manifest.assets.length} files from Romacode ${manifest.romacodeVersion} into ${out}`)

// Terminal: the real TUI in VHS (ttyd + headless Chrome), with an isolated HOME, a fixture repo and the
// scripted model. Three beats per mode: the home screen with the prompt typed, the diff with the
// permission prompt, and the finished run.
async function captureTerminal() {
  const work = path.join(out, ".work", "terminal")
  const home = path.join(work, "home")
  const model = startStubModel()
  const port = model.port ?? 0
  await mkdir(path.join(out, "terminal"), { recursive: true })
  const shots = await Array.fromAsync(modes, async (mode) => {
    await rm(work, { recursive: true, force: true })
    await writeTerminalFixture(home, mode, port)
    const tape = path.join(work, `${mode}.tape`)
    const file = (id: string) => path.join(out, "terminal", `terminal-${id}-${mode}@2x.png`)
    await Bun.write(tape, terminalTape(home, mode, file))
    // The tape exports the isolated environment itself; VHS keeps the real HOME to find its browser.
    const result = await $`vhs ${tape}`.cwd(work).nothrow().quiet()
    if (result.exitCode !== 0) throw new Error(`vhs failed (${mode}):\n${result.stderr}`)
    return ["home", "permission", "done"].map((id) => ({
      surface: "terminal",
      id,
      mode,
      file: path.relative(out, file(id)),
    }))
  })
  model."#;
