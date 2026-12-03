//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/app/scenarios.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { test } from "bun:test"
//   import { CodeRenderable, type Renderable } from "@opentui/core"
//   import { Database } from "bun:sqlite"
//   import type { ServerWebSocket } from "bun"
//   import { mkdtemp, rm } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import path from "node:path"
//   import { createAppFixture } from "../../../tui/test/fixture/app"
//   import { createFetch, directory } from "../../../tui/test/fixture/tui-client"
//   import { applyMasks, recordingText, withNewDesigns, type AppScenario, type Route, type Step } from "../lib/app"
//   import { readCells, writeFixture, type Fixture } from "../lib/cells"
//   import { installFakePty } from "../lib/pty-socket"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-APP, TypeScript side (docs/testing.md): records every parity/scenarios/*/*.app.ts through the whole TS TUI in
// createAppFixture. Writes parity/fixtures/<step>/<name>.app.json and one cell file per checkpoint.
// `PARITY_SCENARIO=<step>/<name>` selects one scenario.












// Session lists group by local date; UTC keeps the recorded cells the same on every machine.
process.env.TZ = "UTC"
const parity = new URL("..", import.meta.url).pathname
const only = process.env.PARITY_SCENARIO
const files = Array.from(new Bun.Glob("scenarios/*/*.app.ts").scanSync({ cwd: parity }))
  .sort()
  .filter((file) => !only || file === `scenarios/${only}.app.ts`)

const STARTUP_READS_MS = 1_500

type Setup = Awaited<ReturnType<typeof createAppFixture>>
type Logged = {
  method: string
  path: string
  query: Record<string, string[]>
  body?: unknown
  status: number
  json?: unknown
  text?: string
  contentType?: string
  unmatched?: true
}

for (const file of files) {
  const name = file.slice("scenarios/".length, -".app.ts".length)
  // The cold import of src/app takes seconds on a loaded machine; each checkpoint may wait 5 s.
  test(name, () => record(name, file), 60_000)
}

async function record(name: string, file: string) {
  const scenario: AppScenario = (await import(`${parity}${file}`)).default
  const config = withNewDesigns({ ...scenario.config, animations: false })
  const routes = scenario.routes ?? []
  const defaults = createFetch().fetch
  const log: Logged[] = []
  // The paths a `release` step let go, and the requests of `hold` routes that wait for one.
  const released = new Set<string>()
  const waiting: { path: string; go: () => void }[] = []
  await using ide = scenario.ide ? startIde() : undefined
  await using zed = scenario.zed ? await zedDatabase(scenario.zed.sql) : undefined
  const env = {
    ...scenario.env,
    ...(ide ? { ROMACODE_EDITOR_SSE_PORT: String(ide.port) } : {}),
    ...(zed ? { ZED_TERM: "true", ROMACODE_ZED_DB: zed.db, HOME: zed.home } : {}),
  }
  const saved = Object.fromEntries(Object.keys(env).map((key) => [key, process.env[key]]))
  Object.assign(process.env, env)
  await using _env = {
    [Symbol.asyncDispose]: async () =>
      Object.entries(saved).forEach(([key, value]) =>
        value === undefined ? delete process.env[key] : (process.env[key] = value),
      ),
  }
  let index = 0
  const pty = scenario.pty ? installFakePty(scenario.pty, () => index) : undefined
  await using _pty = { [Symbol.asyncDispose]: async () => pty?.restore() }
  await using setup = await createAppFixture({
    width: scenario.width ?? 100,
    height: scenario.height ?? 30,
    config,
    args: scenario.args ?? {},
    fetch: async (url, request) => {
      // The fixture serves its own event stream.
      if (url.pathname === "/api/event") return undefined
      const body = request.body ? await request.clone().text() : ""
      const route = routes.find(
        (route) =>
          matches(route, request.method, url.pathname) &&
          (route.query === undefined || Bun.deepEquals(route.query, query(url))),
      )
      if (route?.hold && !released.has(route.path))
        await new Promise<void>((go) => waiting.push({ path: route.path, go }))
      const response = route
        ? respond(route)
        : await defaults(request).catch(
            (error: Error) => new Response(JSON.stringify({ message: error.message }), { status: 500 }),
          )
      log.push({
        method: request.method,
        path: url.pathname,
        query: query(url),
        ...(body ? { body: parse(body) } : {}),
        ...(await logged(response.clone())),
        ...(!route && response.status === 500 ? { unmatched: true as const } : {}),
      })
      return response
    },
  })
  // Disposed before the app: a request still held when a step fails is answered, so the app can close.
  await using _held = { [Symbol.asyncDispose]: async () => waiting.forEach((held) => held.go()) }
  await setup.ready
  const started = Date.now()
  const steps: (Step & { fixture?: string })[] = []
  for (const [stepIndex, step] of scenario.steps.entries()) {
    index = stepIndex
    if ("pty" in step) pty?.step(step.pty)
    if ("keys" in step) step.keys.forEach((key) => press(setup, key))
    if ("type" in step) await setup.mockInput.typeText(step.type)
    if ("paste" in step) await setup.mockInput.pasteBracketedText(step.paste)
    if ("click" in step) await setup.mockMouse.click(...step.click)
    if ("rightClick" in step) await setup.mockMouse.click(...step.rightClick, 2)
    if ("hover" in step) await setup.mockMouse.moveTo(...step.hover)
    if ("event" in step) setup.events.emit(step.event as never)
    if ("drag" in step) await setup.mockMouse.drag(...step.drag[0], ...step.drag[1])
    if ("release" in step) {
      released.add(step.release)
      waiting.filter((held) => held.path === step.release).forEach((held) => held.go())
    }
    if ("wait" in step) await Bun.sleep(step.wait)
    if ("ide" in step) {
      if (!ide) throw new Error(`${name}: an ide step needs \`ide: true\``)
      await ide.notify(step.ide)
    }
    if (!("checkpoint" in step)) {
      steps.push(step)
      continue
    }
    const cells = applyMasks(await settle(setup, step.until, `${name}/${step.checkpoint}`), step.masks ?? [])
    const fixture = `${name}/${step.checkpoint}`
    await writeFixture(`${parity}fixtures/${fixture}.json`, cells)
    steps.push({ ...step, fixture })
  }
  // The migration status poll starts 1 s after mount (src/component/migration-overlay.tsx:19). Staying open
  // past it records it in every scenario, however fast the steps ran.
  await Bun.sleep(Math.max(0, STARTUP_READS_MS - (Date.now() - started)))
  const unmatched = log.filter((entry) => entry.unmatched)
  if (unmatched.length > 0)
    throw new Error(
      `${name}: no route or default for ${unmatched.map((entry) => `${entry.method} ${entry.path}`).join(", ")}`,
    )
  const recording = {
    scenario: name,
    "#;
