//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/changelog-notes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ChangelogRelease } from "~/lib/changelog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ChangelogFeature = String /* { title: string */; // original: type ChangelogFeature = { title: string
pub type ChangelogNote = String /* { text: string */; // original: type ChangelogNote = { text: string
pub type ChangelogMedia = String /* { type: "image" | "video" */; // original: type ChangelogMedia = { type: "image" | "video"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReleaseNotes {
    pub features: Vec<ChangelogFeature>,
    pub breaking: Vec<ChangelogFeature>,
    pub improved: Vec<ChangelogNote>,
    pub fixed: Vec<ChangelogNote>,
    pub media: Vec<ChangelogMedia>,
}
pub type ChangelogEntry = String /* {
  /** `YYYY-MM-DD`, in UTC. 
  date: string
  /** Newest first */; // original: type ChangelogEntry = {
  /** `YYYY-MM-DD`, in UTC. 
  date: string
  /** Newest first
pub type ChangelogArea = String /* { key: string */; // original: type ChangelogArea = { key: string
pub type ChangelogView = String /* {
  ok: boolean
  entries: ChangelogEntry[]
  page: number
  pages: number
  areas: ChangelogArea[]
  headings: ChangelogArea[]
  filter: string[]
  /** For one entry: the newer and older entries next to it. 
  newer?: { tag: string */; // original: type ChangelogView = {
  ok: boolean
  entries: ChangelogEntry[]
  page: number
  pages: number
  areas: ChangelogArea[]
  headings: ChangelogArea[]
  filter: string[]
  /** For one entry: the newer and older entries next to it. 
  newer?: { tag: string
pub const changelogPageSize: i64 = 10;
pub type BodyBlock = String /* | { type: "p" */; // original: type BodyBlock = | { type: "p"
// Original TypeScript signature (returns ReleaseNotes).
pub fn parseReleaseNotes(_body: String) {
    // const highlights: string[] = []
    //   const breaking: { title: string; lines: string[] }[] = []
    //   const notes: { text: string; area: string; kind: "improved" | "fixed" }[] = []
    //   let mode: "none" | "highlights" | "breaking" | "notes" = "none"
    //   let breakingLevel = 0
    //   let area = ""
    //   let kind: "improved" | "fixed" = "improved"
    //   let fence = false
    //
    //   const media = releaseMedia(body)
    //   for (const line of body.replace(/\r/g, "").split("\n")) {
    //     const fenceLine = line.trimStart().startsWith("```")
    //     if (fence || fenceLine) {
    //       if (fenceLine) fence = !fence
    //       if (mode === "breaking") breakingItem(breaking).lines.push(line)
    //       continue
    //     }
    //
    //     const heading = line.match(/^(#{1,6})\s+(.+?)\s*$/)
    //     if (heading) {
    //       const level = heading[1].length
    //       const text = heading[2]
    //       if (/^highlights$/i.test(text)) {
    //         mode = "highlights"
    //         continue
    //       }
    //       if (/^breaking changes?$/i.test(text)) {
    //         mode = "breaking"
    //         breakingLevel = level
    //         continue
    //       }
    //       if (mode === "breaking" && level > breakingLevel) {
    //         breaking.push({ title: text, lines: [] })
    //         continue
    //       }
    //       const headingKind = noteKind(text)
    //       if (headingKind) {
    //         mode = "notes"
    //         kind = headingKind
    //         continue
    //       }
    //       mode = "notes"
    //       area = text
    //       kind = "improved"
    //       continue
    //     }
    //
    //     if (line.startsWith("**Thank you")) {
    //       mode = "none"
    //       continue
    //     }
    //     if (mode === "breaking") {
    //       if (line.trim() || breaking.length > 0) breakingItem(breaking).lines.push(line)
    //       continue
    //     }
    //     const item = line.match(/^[-*]\s+(.+)$/)
    //     if (!item) continue
    //     if (mode === "highlights") highlights.push(item[1].trim())
    //     if (mode === "notes") notes.push({ text: item[1].trim(), area, kind })
    //   }
    // // ... (truncated 35 lines)
}
pub fn changelogTimeline(_releases: Vec<ChangelogRelease>, _areas: Vec<String>) {
    // const units = releases
    //     .filter((release) => /^v\d/.test(release.tag))
    //     .map((release) => {
    //       const notes = areas ? onlyAreas(release.notes, areas) : release.notes
    //       return {
    //         date: release.date.slice(0, 10),
    //         releases: [{ tag: release.tag, url: release.url }],
    //         notes,
    //         hiddenFeatures: release.notes.features.length - notes.features.length,
    //       }
    //     })
    //     .filter((unit) => noteCount(unit.notes) > 0)
    //   const days = units.reduce<(typeof units)[]>((acc, unit) => {
    //     const last = acc.at(-1)
    //     if (last?.[0].date === unit.date) last.push(unit)
    //     else acc.push([unit])
    //     return acc
    //   }, [])
    //   // Merged releases stay newest first, so the newest tag names the entry.
    //   const order = new Map(releases.map((release, index) => [release.tag, index]))
    //   const sorted = (unit: (typeof units)[number]) => ({
    //     ...unit,
    //     releases: unit.releases.toSorted((a, b) => (order.get(a.tag) ?? 0) - (order.get(b.tag) ?? 0)),
    //   })
    //   // Filtered, each release stays its own entry, so it links to the page that shows it: merging
    //   // would fold a release whose few notes in these areas made it tiny into a different release's page.
    //   if (areas) return units.map((unit) => entry(unit))
    //   return days.flatMap((day) => {
    //     const big = day.filter((unit) => !tiny(unit.notes))
    //     if (big.length === 0) return [entry(sorted(day.reduce(merge)))]
    //     return big.map((unit, index) =>
    //       entry(sorted(index === 0 ? day.filter((item) => tiny(item.notes)).reduce(merge, unit) : unit)),
    //     )
    //   })
    // }
    //
    // /** Entries grouped by day, for the date column. * /
    // export function changelogDays(entries: ChangelogEntry[]) {
    //   return entries.reduce<{ date: string
}
pub fn changelogDays(_entries: Vec<ChangelogEntry>) {
    // return entries.reduce<{ date: string; entries: ChangelogEntry[] }[]>((acc, item) => {
    //     const last = acc.at(-1)
    //     if (last?.date === item.date) last.entries.push(item)
    //     else acc.push({ date: item.date, entries: [item] })
    //     return acc
    //   }, [])
}
pub fn areaLabel(_area: String) {
    // if (area === "TUI") return "Terminal"
    //   return area
}
pub fn areaKey(_area: String) {
    // return areaLabel(area)
    //     .toLowerCase()
    //     .replace(/[^a-z0-9]+/g, "-")
}
pub fn productArea(_area: String) {
    // if (/desktop/i.test(area)) return "Desktop"
    //   if (/\b(tui|terminal)\b/i.test(area)) return "Terminal"
    //   if (/\bsdk\b/i.test(area)) return "SDK"
    //   if (/extension|plugin/i.test(area)) return "Extensions"
    //   if (/^core$|server|provider|model|permission|auth/i.test(area)) return "Core"
}
pub fn changelogAreas(_releases: Vec<ChangelogRelease>) {
    // const counts = releases
    //     .flatMap((release) => [...release.notes.improved, ...release.notes.fixed].flatMap((note) => note.areas))
    //     .reduce((acc, area) => acc.set(area, (acc.get(area) ?? 0) + 1), new Map<string, number>())
    //   return [...counts.entries()].sort((a, b) => b[1] - a[1]).map(([area]) => area)
}
pub fn areaKeys(_value: String /* string | string[] | undefined | null */) {
    // return unique(
    //     [value ?? []]
    //       .flat()
    //       .flatMap((item) => item.split(","))
    //       .map((key) => key.trim().toLowerCase()),
    //   ).filter(Boolean)
}
// Original TypeScript signature (returns ChangelogView).
pub fn changelogView(_releases: Vec<ChangelogRelease>, _options: String /* { page?: number; filter?: string[]; size?: number } = {} */) {
    // const all = changelogAreas(releases)
    //   // A key picks a heading itself (`?area=misc`) or a product area with all its headings (`?area=core`).
    //   const keys = (area: string) => [areaKey(area), ...[productArea(area) ?? []].flat().map(areaKey)]
    //   const chosen = all.filter((area) => keys(area).some((key) => options.filter?.includes(key)))
    //   // A filter for areas the notes don't use (yet) shows nothing, not everything.
    //   const entries =
    //     options.filter && options.filter.length > 0 && chosen.length === 0
    //       ? []
    //       : changelogTimeline(releases, chosen.length > 0 ? chosen : undefined)
    //   const size = options.size ?? changelogPageSize
    //   const pages = Math.max(1, Math.ceil(entries.length / size))
    //   const page = Math.min(Math.max(1, Math.floor(options.page ?? 1)), pages)
    //   return {
    //     ok: releases.length > 0,
    //     entries: entries.slice((page - 1) * size, page * size),
    //     page,
    //     pages,
    //     areas: productAreaLabels
    //       .filter((label) => all.some((area) => productArea(area) === label))
    //       .map((label) => ({ key: areaKey(label), label })),
    //     headings: all.map((area) => ({ key: areaKey(area), label: areaLabel(area) })),
    //     filter: (options.filter ?? []).filter((key) => chosen.some((area) => keys(area).includes(key))),
    //   }
    // }
    //
    // /** The entry that includes the release `tag` (merged entries answer to each of their tags), with its neighbours. * /
    // export function changelogEntryView(releases: ChangelogRelease[], tag: string, stale?: boolean): ChangelogView {
    //   const entries = changelogTimeline(releases)
    //   const index = entries.findIndex((item) => item.releases.some((release) => release.tag === tag))
    //   const link = (item?: ChangelogEntry) => item && { tag: item.releases[0].tag, title: item.title }
    //   return {
    //     ok: releases.length > 0,
    //     entries: index >= 0 ? [entries[index]] : [],
    //     page: 1,
    //     pages: 1,
    //     areas: [],
    //     headings: [],
    //     filter: [],
    //     newer: index > 0 ? link(entries[index - 1]) : undefined,
    //     older: index >= 0 ? link(entries[index + 1]) : undefined,
    //     stale,
    //   }
    // }
    //
    // /**
    //  * The HTTP status of one release's page and JSON. A tag missing from GitHub's own list is a 404; one
    //  * missing from a stand-in list, or with no list at all, is a 503, because it may be a release the
    //  * stand-in doesn't have.
    //  * /
    // export function entryStatus(view: ChangelogView) {
    //   if (view.entries.length) return 200
    //   return view.ok && !view.stale ? 404 : 503
    // }
    //
    // /** The `?page=…&area=…` query for a changelog view, without the defaults. * /
    // export function changelogQuery(options: { page?: number; filter?: string[] }) {
    //   const params = [
    //     options.filter && options.filter.length > 0 && `area=${options.filter.join(",")}`,
    //     options.page && options.page > 1 && `page=${options.page}`,
    //   ].filter(Boolean)
    // // ... (truncated 144 lines)
}
// Original TypeScript signature (returns ChangelogView).
pub fn changelogEntryView(_releases: Vec<ChangelogRelease>, _tag: String, _stale: bool) {
    // const entries = changelogTimeline(releases)
    //   const index = entries.findIndex((item) => item.releases.some((release) => release.tag === tag))
    //   const link = (item?: ChangelogEntry) => item && { tag: item.releases[0].tag, title: item.title }
    //   return {
    //     ok: releases.length > 0,
    //     entries: index >= 0 ? [entries[index]] : [],
    //     page: 1,
    //     pages: 1,
    //     areas: [],
    //     headings: [],
    //     filter: [],
    //     newer: index > 0 ? link(entries[index - 1]) : undefined,
    //     older: index >= 0 ? link(entries[index + 1]) : undefined,
    //     stale,
    //   }
}
pub fn entryStatus(_view: ChangelogView) {
    // if (view.entries.length) return 200
    //   return view.ok && !view.stale ? 404 : 503
}
pub fn changelogQuery(_options: String /* { page?: number; filter?: string[] } */) {
    // const params = [
    //     options.filter && options.filter.length > 0 && `area=${options.filter.join(",")}`,
    //     options.page && options.page > 1 && `page=${options.page}`,
    //   ].filter(Boolean)
    //   return params.length > 0 ? `?${params.join("&")}` : ""
}
pub fn bodyBlocks(_body: String) {
    // return body
    //     .split("\n")
    //     .reduce<{ blocks: BodyBlock[]; open: boolean }>(
    //       (acc, line) => {
    //         const last = acc.blocks.at(-1)
    //         if (last?.type === "code" && acc.open) {
    //           if (line.trimStart().startsWith("```")) return { blocks: acc.blocks, open: false }
    //           last.text = last.text ? `${last.text}\n${line}` : line
    //           return acc
    //         }
    //         if (line.trimStart().startsWith("```"))
    //           return { blocks: [...acc.blocks, { type: "code", lang: line.trim().slice(3), text: "" }], open: true }
    //         if (!line.trim()) return { blocks: [...acc.blocks, { type: "p", text: "" }], open: false }
    //         const item = line.match(/^\s*[-*]\s+(.+)$/)
    //         if (item && last?.type === "list") {
    //           last.items.push(item[1])
    //           return acc
    //         }
    //         if (item) return { blocks: [...acc.blocks, { type: "list", items: [item[1]] }], open: false }
    //         if (last?.type === "p") {
    //           last.text = last.text ? `${last.text} ${line.trim()}` : line.trim()
    //           return acc
    //         }
    //         return { blocks: [...acc.blocks, { type: "p", text: line.trim() }], open: false }
    //       },
    //       { blocks: [], open: false },
    //     )
    //     .blocks.filter((block) => block.type !== "p" || block.text)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Turns GitHub release notes into the changelog timeline: one entry per release (tiny releases on
// the same day merge), each with a title and summary taken from the notes themselves.


/**
 * A highlight or breaking change: a short title and the text below it. `areas` are the note
 * sections it touches; `prs` the pull requests it links and `credits` the GitHub users it thanks,
 * both kept out of the text and shown after it.
 */
 body: string; areas: string[]; prs: string[]; credits: string[] }
/** One improvement or fix, as Markdown, with the note sections (Core, TUI, Desktop…) it was listed under. */
 areas: string[]; prs: string[]; credits: string[] }
/** An image or video in the release notes, with its text alternative (empty when the notes give none). */
 src: string; alt: string }

 the first tag names the entry's page, `/changelog/<tag>`. */
  releases: { tag: string; url: string }[]
  title: string
  summary: string
  /** The pull requests and credits of the highlight or note the title and summary come from. */
  refs: { prs: string[]; credits: string[] }
  features: ChangelogFeature[]
  breaking: ChangelogFeature[]
  improved: ChangelogNote[]
  fixed: ChangelogNote[]
  media: ChangelogMedia[]
  /** The release's highlights an area filter left out; the entry links to its page for them. */
  hiddenFeatures: number
}

/** An area the notes are filed under: its key in `?area=`, and its label. */
 label: string }

/**
 * What one changelog view shows: a page of the timeline (or one entry, with its neighbours), the
 * areas there are to filter by and the ones chosen. `areas` are the product areas; `headings` are
 * every section heading the notes use, one-off ones from old releases too (Settings › Changelog
 * filters: "all headings"). `ok` is false when no releases loaded at all.
 */
 title: string }
  older?: { tag: string; title: string }
  /** The releases are a stand-in (the build snapshot or the last good list) because GitHub failed just now. */
  stale?: boolean
}

/** Entries per changelog page. */
 text: string }
  | { type: "list"; items: string[] }
  | { type: "code"; lang: string; text: string }

const pullRequest = /\[#(\d+)\]\([^)]*\)/g

/**
 * Reads both release note formats: v2 (`### Highlights`, `### Core` › `#### Bug fixes`) and v1
 * (`## Core` › `### Bugfixes`). Notes repeated from a highlight (same pull requests) are dropped,
 * and the same note listed under several sections is kept once with all of them.
 */


/**
 * The timeline, newest first. Releases with no notes for the chosen areas are left out. Unfiltered,
 * tiny releases (no highlights, at most three notes) merge into another release from the same day.
 * Only app releases (`v…` tags) count; package releases such as the process daemon do not.
 */
ts label in lower case, so `?area=terminal` picks the TUI notes. */


/** The product areas the changelog filters by, in this order. */
const productAreaLabels = ["Desktop", "Core", "Terminal", "SDK", "Extensions"]

/**
 * The product area a release note section belongs to. Most releases use the areas themselves (and
 * "TUI" for Terminal); a few old releases used one-off headings, such as "Desktop App Improvements"
 * or "Providers & Models", which go to the area they are about. Headings about no one area ("Misc",
 * "Other Changes", "UI/UX Improvements") have none: their notes show under All only.
 */


/** Every area the notes use, most used first. */


/** Area keys from `?area=` (comma-separated, repeated, or both). */


/**
 * One page of the timeline, filtered to the areas whose keys are in `filter` (all of them when none
 * is). Pages count from 1; a page past the end shows the last one.
 */"#;
