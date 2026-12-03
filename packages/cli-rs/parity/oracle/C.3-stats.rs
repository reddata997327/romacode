//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/C.3-stats.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionStatsInfo } from "@romacode/client"
//   import { activityCalendar } from "../../../util/src/activity-calendar"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-ORACLE for C.3: `activityCalendar` and the `stats` command's `renderStats` over fixed inputs. Writes
// parity/fixtures/C.3/stats.json; the tests in crates/cli/src/commands/stats.rs evaluate the Rust ports
// on the same inputs and compare.
//
// Both read process state: `activityCalendar` takes local dates (TZ), and the stats palette comes from
// COLORFGBG when the module loads. So each time zone and each COLORFGBG runs in a child process. The
// time zones have fixed offsets, which the Rust test can rebuild with `FixedOffset`.


type Child = { kind: "calendar"; tz: string } | { kind: "render"; colorfgbg?: string }

if (process.env.C3_ORACLE_CHILD) {
  const child = JSON.parse(process.env.C3_ORACLE_CHILD) as Child
  console.log(JSON.stringify(child.kind === "calendar" ? calendarCases() : await renderCases()))
  process.exit(0)
}

// `Etc/GMT-9` is UTC+9 (POSIX signs are inverted).
const zones = [
  { tz: "UTC", offset: 0 },
  { tz: "Etc/GMT-9", offset: 9 * 3600 },
  { tz: "Etc/GMT+5", offset: -5 * 3600 },
]
const palettes = [undefined, "15;0", "0;15", "0;7", "15;6", "15;default"]

const calendar = zones.flatMap((zone) =>
  run({ kind: "calendar", tz: zone.tz }, { TZ: zone.tz }).map((item: object) => ({ ...zone, ...item })),
)
const renders = palettes.map((colorfgbg) => ({
  colorfgbg: colorfgbg ?? null,
  ...run({ kind: "render", colorfgbg }, { TZ: "UTC", ...(colorfgbg === undefined ? {} : { COLORFGBG: colorfgbg }) }),
}))
// Without color the palette does not matter, so only the first palette keeps those cases.
const render = renders.map((item, index) => ({
  colorfgbg: item.colorfgbg,
  cases: item.cases.filter((entry: { options: { color: boolean } }) => index === 0 || entry.options.color),
}))

const file = new URL("../fixtures/C.3/stats.json", import.meta.url).pathname
// One case per line: the calendars and the colored renders are too long to indent.
const lines = (items: unknown[]) => `[\n${items.map((item) => JSON.stringify(item)).join(",\n")}\n]`
await Bun.write(
  file,
  `{\n"calendar": ${lines(calendar)},\n"stats": ${JSON.stringify(renders[0].stats)},\n"render": [\n${render
    .map((item) => `{"colorfgbg": ${JSON.stringify(item.colorfgbg)}, "cases": ${lines(item.cases)}}`)
    .join(",\n")}\n]\n}\n`,
)
const count = render.reduce((sum, item) => sum + item.cases.length, 0)
console.log(`stats: ${calendar.length} calendar cases, ${count} renders over ${render.length} palettes`)

function run(child: Child, env: Record<string, string>) {
  const base = Object.fromEntries(Object.entries(process.env).filter(([key]) => key !== "COLORFGBG"))
  const proc = Bun.spawnSync(["bun", "run", import.meta.path], {
    env: { ...base, ...env, C3_ORACLE_CHILD: JSON.stringify(child) },
    stderr: "inherit",
  })
  if (proc.exitCode !== 0) throw new Error(`oracle child ${JSON.stringify(child)} failed`)
  return JSON.parse(proc.stdout.toString())
}

function calendarCases() {
  const at = (year: number, month: number, day: number, hour = 0) => new Date(year, month, day, hour).getTime()
  const days = (from: string, count: number, steps: (index: number) => number) =>
    Array.from({ length: count }, (_, index) => {
      const date = new Date(`${from}T00:00:00Z`)
      date.setUTCDate(date.getUTCDate() + index)
      return { date: date.toISOString().slice(0, 10), steps: steps(index) }
    })
  const short = [
    { date: "2026-01-01", steps: 1 },
    { date: "2026-01-02", steps: 50 },
  ]
  const inputs = [
    { name: "two weeks", activity: short, from: at(2026, 0, 1), to: at(2026, 0, 8), maxWeeks: 53 },
    { name: "clipped to one week", activity: [], from: at(2026, 0, 1), to: at(2026, 0, 8), maxWeeks: 1 },
    { name: "capped at 53 weeks", activity: short, from: at(2020, 0, 1), to: at(2026, 0, 8), maxWeeks: 200 },
    { name: "partial months", activity: short, from: at(2026, 3, 29), to: at(2026, 4, 20), maxWeeks: 53 },
    { name: "one day", activity: short, from: at(2026, 3, 1), to: at(2026, 3, 2), maxWeeks: 53 },
    { name: "year boundary", activity: short, from: at(2025, 11, 22), to: at(2026, 0, 12), maxWeeks: 53 },
    {
      name: "leap day",
      activity: [
        { date: "2024-02-29", steps: 1 },
        { date: "2024-03-10", steps: 1 },
      ],
      from: at(2024, 1, 26),
      to: at(2024, 2, 12),
      maxWeeks: 53,
    },
    {
      name: "one distinct count",
      activity: short.map((day) => ({ ...day, steps: 10 })),
      from: at(2026, 0, 1),
      to: at(2026, 0, 8),
      maxWeeks: 53,
    },
    {
      name: "eight levels",
      activity: days("2026-01-01", 8, (index) => index + 1),
      from: at(2026, 0, 1),
      to: at(2026, 0, 10),
      maxWeeks: 53,
    },
    {
      name: "clipped keeps range levels",
      activity: [
        { date: "2026-01-01", steps: 50 },
        { date: "2026-01-05", steps: 1 },
      ],
      from: at(2026, 0, 1),
      to: at(2026, 0, 8),
      maxWeeks: 1,
    },
    { name: "empty range", activity: [], from: at(2026, 0, 1), to: at(2026, 0, 1), maxWeeks: 53 },
    { name: "reversed range", activity: [], from: at(2026, 0, 8), to: at(2026, 0, 1), maxWeeks: 53 },
    {
      name: "a year so far, mid-day end",
      activity: days("2026-01-01", 300, (index) => (index * 37) % 23),
      from: at(2026, 0, 1),
      to: at(2026, 9, 27, 15) + 1,
      maxWeeks: 76,
    },
    {
      name: "a past year, narrow",
      activity: days("2025-03-01", 40, (index) => (index % 5) * 3),
      from: at(2025, 0, 1),
      to: at(2026, 0, 1),
      maxWeeks: 16.7,
    },
    { name: "negative width", activity: short, from: at(2026, 0, 1), to: at(2026, 0, 20), maxWeeks: -3 },
    {
      name: "duplicate dates and outside activity",
      activity: [
        { date: "2026-01-03", steps: 4 },
        { date: "2026-01-03", steps: 9 },
        { date: "2025-06-01", steps: 100 },
        { date: "2026-01-04", steps: 0 },
      ],
      from: at(2026, 0, 1),
      to: at(2026, 0, 8),
      maxWeeks: 53,
    },
    { name: "UTC-midnight edges", ac"#;
