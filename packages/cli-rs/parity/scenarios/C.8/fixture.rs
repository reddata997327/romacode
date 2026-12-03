//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mkdir, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import { command, type Side } from "../../cli/client"
//   import type { Route } from "../../lib/fake-server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnvItem {
    pub ROMACODE_CHANNEL: String,
    pub ROMACODE_TS_BIN: String,
}

pub fn env() -> Vec<EnvItem> {
    vec![
        EnvItem { ROMACODE_CHANNEL: "local", ROMACODE_TS_BIN: "/nonexistent/romacode-ts" },
    ]
}
pub const configFile: &str = "home/.config/romacode/service-local.json";
// Original TypeScript signature (async in the original).
pub fn writeConfig(_root: String, _config: String) {
    // await mkdir(path.join(root, "home/.config/romacode"), { recursive: true })
    //   await writeFile(path.join(root, configFile), JSON.stringify(config, null, 2) + "\n", { mode: 0o600 })
}
// Original TypeScript signature (async in the original).
pub fn register(_root: String, _server: String, _password: String) {
    // if (server === undefined || password === undefined) throw new Error("register needs the fake server")
    //   await mkdir(path.join(root, "home/.local/state/romacode"), { recursive: true })
    //   await writeFile(
    //     path.join(root, "home/.local/state/romacode/service-local.json"),
    //     JSON.stringify({ id: "fake", version: "local", url: server, pid: process.pid, password }),
    //     { mode: 0o600 },
    //   )
}
// Original TypeScript signature (returns Route).
pub fn info(_urls: Vec<String>) {
    // return {
    //     path: "/api/info",
    //     json: { version: "local", pid: process.pid, urls, paths: { tmp: "/tmp" }, capabilities: { persistentPty: true } },
    //   }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PairRouteItem {
    pub method: String,
    pub path: String,
    pub json: String,
}

pub fn pairRoute() -> Vec<PairRouteItem> {
    vec![
        PairRouteItem { method: "POST", path: "/api/pair", json: "{\"code\": \"PAIRCODE42\", \"expires_in\": 600}" },
    ]
}
pub fn script(_steps: Vec<Vec<String>>, _options: String /* { cat?: boolean } = {} */) {
    // return (side: Side) => {
    //     // TS from source prints a stack trace under an error; it names TS internals, so it is dropped.
    //     const lines = steps.map(
    //       (args) =>
    //         `${command(side, args).map(quote).join(" ")} 2>"$TMPDIR/stderr"; code=$?; grep -v '^    at ' "$TMPDIR/stderr" >&2; echo "exit $code"`,
    //     )
    //     if (options.cat) lines.push(`cat ${quote(path.join("..", configFile))}`)
    //     return ["sh", "-c", lines.join("\n")]
    //   }
}
pub fn quote(_arg: String) {
    // return `'${arg.replaceAll("'", `'\\''`)}'`
    // }
    //
    // // One command, without the `--server` flag P-CLI otherwise appends: these commands find the service themselves.
    // export function only(args: string[]) {
    //   return (side: Side) => command(side, args)
    // }
    //
    // // `only`, with the port numbers on stderr masked: `pair`'s SSH hint names the fake server's port, which differs
    // // between the sides.
    // export function masked(args: string[]) {
    //   return (side: Side) => [
    //     "sh",
    //     "-c",
    //     `${command(side, args).map(quote).join(" ")} 2>"$TMPDIR/stderr"
}
pub fn only(_args: Vec<String>) {
    // return (side: Side) => command(side, args)
}
pub fn masked(_args: Vec<String>) {
    // return (side: Side) => [
    //     "sh",
    //     "-c",
    //     `${command(side, args).map(quote).join(" ")} 2>"$TMPDIR/stderr"; code=$?; sed -E 's/\\b[0-9]{4,5}\\b/<port>/g' "$TMPDIR/stderr" >&2; exit $code`,
    //   ]
}
// Original TypeScript signature (async in the original).
pub fn tunnel(_root: String, _hostname: String) {
    // const dir = path.join(root, "home/.local/share/opentunnel/default")
    //   await mkdir(dir, { recursive: true })
    //   await writeFile(
    //     path.join(dir, "tunnel.json"),
    //     JSON.stringify({ id: "tun_test", hostname, certificateExpiry: "2099-01-01T00:00:00.000Z" }),
    //   )
    //   for (const name of ["token", "private-key.pem", "certificate.pem", "chain.pem"])
    //     await writeFile(path.join(dir, name), name === "chain.pem" ? "" : "x")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// What the C.8 (`service`) and C.9 (`pair`) scenarios share. Both clients run in the sandbox as channel
// `local`, the channel of the TS CLI from source: config and registration are `service-local.json` under the
// sandbox's XDG roots. A registered service is the fake server, under this runner's pid, so discovery accepts
// it; no scenario stops a registered service, which would signal the runner. `romacode-native` gets a TS binary that
// does not exist, so it can never start a real service.








// `/api/info` of the registered fake service: the runner's pid, as in the registration.


// Several commands in one shell, each followed by its exit code, then the config file, so a case compares what the
// edits wrote."#;
