#!/usr/bin/env node
// npm entry point for romacode. Fetches the matching GitHub release once,
// caches the binaries under ~/.cache/romacode, then runs the native CLI.
import { spawn, spawnSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = "reddata997327/romacode";
const ASSET = "romacode-linux-x86_64.tar.gz";

function fail(message) {
  console.error(`romacode: ${message}`);
  process.exit(1);
}

function cacheRoot(version) {
  const base = process.env.XDG_CACHE_HOME || join(homedir(), ".cache");
  return join(base, "romacode", "bin", version);
}

function runChecked(command, args, options = {}) {
  const result = spawnSync(command, args, { stdio: options.stdio ?? "inherit" });
  if (result.error) fail(`failed to run ${command}: ${result.error.message}`);
  if (result.status !== 0) fail(`${command} exited with status ${result.status}`);
  return result;
}

async function download(url, destination) {
  const response = await fetch(url, { redirect: "follow" });
  if (!response.ok) fail(`download failed (${response.status}): ${url}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  writeFileSync(destination, bytes);
}

async function ensureBinary(version) {
  if (process.platform !== "linux" || process.arch !== "x64") {
    fail(`prebuilt binaries are Linux x86_64 only (this is ${process.platform} ${process.arch}); install from source instead`);
  }

  const root = cacheRoot(version);
  const client = join(root, "romacode");
  const server = join(root, "romacode-server");
  if (existsSync(client) && existsSync(server)) return client;

  const tag = process.env.ROMACODE_RELEASE_TAG || `v${version}`;
  const url = `https://github.com/${REPO}/releases/download/${tag}/${ASSET}`;
  const staging = mkdtempSync(join(tmpdir(), "romacode-"));
  try {
    const archive = join(staging, ASSET);
    console.error(`romacode: downloading ${url}`);
    await download(url, archive);
    runChecked("tar", ["-xzf", archive, "-C", staging]);
    const names = readdirSync(staging);
    if (!names.includes("romacode") || !names.includes("romacode-server")) {
      fail(`release archive is missing romacode or romacode-server`);
    }
    mkdirSync(root, { recursive: true });
    copyFileSync(join(staging, "romacode"), client);
    copyFileSync(join(staging, "romacode-server"), server);
    chmodSync(client, 0o755);
    chmodSync(server, 0o755);
    return client;
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
}

const override = process.env.ROMACODE_BIN;
const scriptPath = realpathSync(fileURLToPath(import.meta.url));
const rootDir = dirname(dirname(scriptPath));
const pkg = JSON.parse(readFileSync(join(rootDir, "package.json"), "utf8"));
const version = process.env.ROMACODE_RELEASE_VERSION || pkg.version;

const binary = override || (await ensureBinary(version));
const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });
child.on("error", (error) => fail(error.message));
child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 1);
});
