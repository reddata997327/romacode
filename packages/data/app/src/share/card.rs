//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/share/card.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { translate } from "../i18n"
//   import { dir, tag, type Locale } from "../lib/language"
//   import { shareLogo } from "./logos"
//   import { spectrumLevel, type Spectrum } from "./spectrum"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ShareSeries = String /* { key: string */; // original: type ShareSeries = { key: string
pub type ShareChart = String /* | {
      kind: "stacked"
      // Market share: each column fills the chart height.
      normalized: boolean
      series: ShareSeries[]
      // values[i] is series[i]'s value in the column */; // original: type ShareChart = | {
      kind: "stacked"
      // Market share: each column fills the chart height.
      normalized: boolean
      series: ShareSeries[]
      // values[i] is series[i]'s value in the column
#[derive(Debug, Clone, PartialEq)]
pub enum Tone {
    Up,
    Down,
    New,
    Flat,
}
impl Tone {
    pub fn as_str(&self) -> &'static str {
        match self {
            Tone::Up => "up",
            Tone::Down => "down",
            Tone::New => "new",
            Tone::Flat => "flat",
        }
    }
}
pub type ShareCard = String /* {
  id: string
  // The language of the card's words, including those the card draws itself (the footer, the closing line).
  locale: Locale
  // The winner's name as the headline writes it, which the Leader style sets in the winner's colour.
  highlight?: string
  title: string
  range: string
  // The eyebrow names the range alone, without the title, when the range says what the card is about (a benchmark,
  // time to first token).
  untitled?: boolean
  headline: string
  stat: { value: string */; // original: type ShareCard = {
  id: string
  // The language of the card's words, including those the card draws itself (the footer, the closing line).
  locale: Locale
  // The winner's name as the headline writes it, which the Leader style sets in the winner's colour.
  highlight?: string
  title: string
  range: string
  // The eyebrow names the range alone, without the title, when the range says what the card is about (a benchmark,
  // time to first token).
  untitled?: boolean
  headline: string
  stat: { value: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareOptions {
    pub layout: String /* "headline" | "number" | "chart" */,
    pub theme: String /* "dark" | "light" | "leader" */,
    pub size: String /* "4:5" | "1:1" | "9:16" | "16:9" */,
    pub background: String /* "dots" | "plain" | "band" */,
    pub motion: String /* "highlight" | "build" */,
    pub logo: String /* "lockup" | "full" */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DefaultShareOptionsItem {
    pub layout: String,
    pub theme: String,
    pub size: String,
    pub background: String,
    pub motion: String,
    pub logo: String,
}

pub fn defaultShareOptions() -> Vec<DefaultShareOptionsItem> {
    vec![
        DefaultShareOptionsItem { layout: "headline", theme: "dark", size: "4:5", background: "dots", motion: "highlight", logo: "lockup" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareSizesItem {
    pub 4_5: String,
    pub 1_1: String,
    pub 9_16: String,
    pub 16_9: String,
}

pub fn shareSizes() -> Vec<ShareSizesItem> {
    vec![
        ShareSizesItem { 4_5: "[1080, 1350]", 1_1: "[1080, 1080]", 9_16: "[1080, 1920]", 16_9: "[1920, 1080]" },
    ]
}
pub fn leaderColor(_card: String /* Pick<ShareCard */, __chart__: String) {
    // return card.chart.kind === "stacked" ? (card.chart.series[leaderIndex(card.chart)]?.color ?? "#a684ff") : "#a684ff"
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareTiming {
    pub build: f64,
    pub start: f64,
    pub step: f64,
    pub beat: Option<f64>,
    pub length: Option<f64>,
    pub spectrum: Option<Spectrum>,
}
// Original TypeScript signature (returns ShareTiming).
pub fn barTiming(_bar: f64, _verse: f64, _length: f64, _beat: f64, _spectrum: Spectrum) {
    // // The first strong beat at the verse, from the track's measured beat, so every cut (each half bar) lands on one.
    //   const half = bar / 2
    //   const start = beat + Math.ceil((verse - 0.2 - beat) / half) * half
    //   // The chart builds over half a bar, so it lands on a strong beat.
    //   return { build: half, start, step: half, beat: bar / 4, length, spectrum }
    // }
    //
    // /** Waits for the card's font, so the first frame isn't drawn in the fallback. * /
    // export async function loadShareFonts() {
    //   // OpenMono alone: loading the stand-ins too would reject where a system font such as Consolas is missing.
    //   await Promise.all([document.fonts.load(`400 40px "OpenMono"`), document.fonts.load(`700 40px "OpenMono"`)])
    // }
    //
    // /** The video's length in seconds: the chart builds, each leading series takes a turn, then the still holds. * /
    // export function shareDuration(card: ShareCard, options: ShareOptions, timing = freeTiming) {
    //   return mainLength(card, options, timing) + outroBeats * (timing.beat ?? freeBeat)
    // }
    //
    // // The card's own part of the video, before the closing slides: with music it runs to the track's drop. Embeds play
    // // only this part.
    // export function mainLength(card: ShareCard, options: ShareOptions, timing = freeTiming) {
    //   const intro = introSlides(card, options, timing)?.end ?? 0
    //   // A race runs to its last day just before the closing slides, so it ends on the finished order, not a long hold.
    //   const play = isRace(card)
    //     ? raceLength(card, timing) + raceRest
    //     : turns(card, options, timing).length * timing.step + hold
    //   return timing.length ?? intro + timing.start + play
    // }
    //
    // // A stacked chart over its whole range drawn as an animation over the days (a race), which takes its own
    // // time and needs no legend or highlights.
    // function isRace(card: ShareCard) {
    //   return card.chart.kind === "stacked" && !!card.chart.style && card.chart.day === undefined
    // }
    //
    // // How long the race runs: about a sixth of a second a day, or with music the whole track up to the closing slides,
    // // so it lands on its last day just as they cut in.
    // const raceRest = 0.4
    // function raceLength(card: ShareCard, timing: ShareTiming) {
    //   const days = card.chart.kind === "stacked" ? card.chart.columns.length : 0
    //   if (timing.length) return Math.max(2, timing.length - timing.start - raceRest)
    //   return Math.min(12, Math.max(5, days * 0.16))
    // }
    //
    // // The slides the leaderboard and comparison open with: the headline until the first cut, then a slide a place (the top
    // // three) or two for a comparison (head to head, then the radar, held twice as long), a bar each with music (the cuts on the track's strong
    // // beats, where its highlights would fall) or 1.6 s each without. The Build motion keeps the card alone.
    // function introSlides(card: ShareCard, options: ShareOptions, timing: ShareTiming) {
    //   // Each slide's length in units of one slide; the comparison's radar stays for two, so it can be read.
    //   const units =
    //     card.chart.kind === "podium" ? card.chart.entries.map(() => 1) : card.chart.kind === "versus" ? [1, 2] : []
    //   if (options.motion === "build" || units.length === 0) return undefined
    //   const length = timing.beat ? timing.beat * 4 : 1.6
    //   const grid = timing.beat ? timing.start % length : 0
    //   const first = grid + length * Math.max(1, Math.ceil((1.4 - grid) / length))
    //   const starts = units.map((_, index) => first + units.slice(0, index).reduce((sum, unit) => sum + unit, 0) * length)
    //   return { first, starts, end: first + units.reduce((sum, unit) => sum + unit, 0) * length }
    // }
    //
    // // The closing slides, cut on the beat: the lockup large for 4 beats, the line for 3, then the address for 3. At 96 BPM
    // // ... (truncated 216 lines)
}
// Original TypeScript signature (async in the original).
pub fn loadShareFonts() {
    // // OpenMono alone: loading the stand-ins too would reject where a system font such as Consolas is missing.
    //   await Promise.all([document.fonts.load(`400 40px "OpenMono"`), document.fonts.load(`700 40px "OpenMono"`)])
}
pub fn shareDuration(_card: ShareCard, _options: ShareOptions, _timing___freeTiming: String) {
    // return mainLength(card, options, timing) + outroBeats * (timing.beat ?? freeBeat)
}
pub fn mainLength(_card: ShareCard, _options: ShareOptions, _timing___freeTiming: String) {
    // const intro = introSlides(card, options, timing)?.end ?? 0
    //   // A race runs to its last day just before the closing slides, so it ends on the finished order, not a long hold.
    //   const play = isRace(card)
    //     ? raceLength(card, timing) + raceRest
    //     : turns(card, options, timing).length * timing.step + hold
    //   return timing.length ?? intro + timing.start + play
}
pub fn drawShareCard(_ctx: CanvasRenderingContext2D, _input: ShareCard, _options: ShareOptions, _at: f64, _timing___freeTiming: String) {
    // const [width, height] = shareSizes[options.size]
    //   const look = options.theme === "leader" ? leaderLook(input) : themed(input, palettes[options.theme])
    //   const colors = look.colors
    //   const card = look.card
    //   ctx.save()
    //   // Every x is a left edge. Names and numbers run left to right; only the card's sentences (drawIntro, drawSlide) take
    //   // a right-to-left language's direction, which orders the words within each line.
    //   ctx.direction = "ltr"
    //   ctx.textAlign = "left"
    //   ctx.clearRect(0, 0, width, height)
    //   ctx.fillStyle = colors.background
    //   ctx.fillRect(0, 0, width, height)
    //   const main = mainLength(card, options, timing)
    //   const total = shareDuration(card, options, timing)
    //   // The equaliser waits for the chart to finish building, then eases in over a beat, and plays on through the slides.
    //   const level =
    //     timing.beat && at >= timing.build && at < total
    //       ? scaled(meter(at, timing.beat, timing.spectrum), settle(at, timing.build, timing.beat))
    //       : undefined
    //   if (at >= main && at < total) {
    //     drawOutro(ctx, card.locale, options, colors, width, height, at - main, timing.beat ?? freeBeat, level)
    //     ctx.restore()
    //     return
    //   }
    //   // The leaderboard and comparison open with slides (introSlides). The card proper follows, its own clock starting when
    //   // they end.
    //   const slides = introSlides(card, options, timing)
    //   if (slides && at < slides.end) {
    //     drawSlide(ctx, card, options, colors, width, height, at, slides)
    //     veilIn(ctx, colors, width, height, at)
    //     ctx.restore()
    //     return
    //   }
    //   const time = slides ? at - slides.end : at
    //
    //   // The footer's baseline sits as far from the bottom as its text from the side; the rule is 56px above its type.
    //   const footer = height - pad
    //   const rule = footer - 26 - 56
    //   // A race names its own rows, so it needs no legend under it.
    //   const race = isRace(card)
    //   const legend = card.chart.kind === "stacked" && !race ? legendLayout(card.chart.series, width, height) : undefined
    //   // A stacked chart keeps one line under it (the total, then each series in turn) while it builds and highlights;
    //   // once the highlights are done it eases shorter to make room for the full legend. The still is that last state.
    //   const reveal = legend ? settle(time, highlightsEnd(card, options, timing), 0.8) : 0
    //   const below = legend ? 96 + (legend.height + 40 - 96) * reveal : 0
    //   const chartBottom = rule - 64 - below
    //   // The dots are gone by the x axis: a stacked chart's baseline sits its axis labels above the chart's bottom.
    //   const baseline = card.chart.kind === "stacked" && !race ? chartBottom - axisHeight : chartBottom
    //   drawBackground(
    //     ctx,
    //     options.background,
    //     colors,
    //     width,
    //     height,
    //     dotGrid(card.chart, width),
    //     baseline * 0.4,
    //     baseline,
    //     // The equaliser plays behind bar charts, but not a race or the dot matrix, which are busy enough.
    //     card.chart.kind === "stacked" && !race && card.chart.style !== "dots" ? level : undefined,
    //   )
    // // ... (truncated 80 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The share card: one section of the home page as a branded image, drawn on a canvas so the preview, the PNG and
// every frame of the video come from the same code. drawShareCard(ctx, card, options, time) draws the card as it
// looks `time` seconds into its animation; time past shareDuration() is the still, which is also the PNG.





 label: string; color: string; value: string }

 series[0] stacks at the bottom. `start` is its first day
      // (YYYY-MM-DD), for the editor's calendar.
      columns: { label: string; values: number[]; start?: string }[]
      // The line under the chart before a series takes it, such as the latest column's total.
      total: { label: string; value: string }
      // A card about one column (a day or a week): its index. The other columns go grey, and the series values, the
      // total and the leader are that column's.
      day?: number
      // Drawn as a race of horizontal bars overtaking each other day by day instead of bars (drawRace); a one-day
      // chart (day set) may instead be a ranked list or a dot matrix (drawDay).
      style?: "race" | "list" | "dots"
    }
  | {
      kind: "ranked"
      rows: { rank: string; label: string; value: string; fill: number }[]
      // A row to highlight, such as a new model where it lands: it takes the leader's colour and the bold, the rest
      // go faint, and the video doesn't step through the rows.
      pinned?: number
    }
  | {
      // The leaderboard's top three: each with its place, model, provider, tokens and change, and its provider's logo
      // (a ProviderIcon id, share/logos.ts) large and faint behind it.
      kind: "podium"
      entries: {
        place: string
        label: string
        provider: string
        value: string
        change: string
        tone: Tone
        logo: string
      }[]
    }
  | {
      // Two models side by side: their names and logos, then a row a metric, each model's value and bar; `lead` is the
      // model the metric favours (higher usage, lower cost), or -1 for a tie.
      kind: "versus"
      models: { label: string; provider: string; logo: string }[]
      // fills: each value against the larger, for the bars; scores: each against the better (1 is the better), for the
      // radar, so the better model reaches the edge whichever way the measure runs.
      rows: { label: string; values: string[]; fills: number[]; scores: number[]; lead: number }[]
    }

 label: string }
  updatedAt: string | null
  url: string
  chart: ShareChart
}

// The Data site's palettes (routes/index.css). Dark sits on the site's own dark page colour (--stats-bg).
const palettes = {
  dark: {
    background: "#0c0c0c",
    text: "#ffffff",
    muted: "#c4c4c4",
    faint: "#8f8f8f",
    line: "#ffffff1f",
    // The grid, bright enough to read with its small dots.
    dot: "#2a2a2a",
    meter: "#8c8c8c",
    idle: "#262626",
    track: "#1c1c1c",
    accent: "#8190ff",
    mark: "#4b4b4b",
    // The first ranked row's bar, and the winner's name in the headline; the Leader style colours them.
    lead: "#8190ff",
    highlight: "#ffffff",
    // A highlighted series lights up in this colour instead of its own (the Top style's white); empty keeps its own.
    spotlight: "",
    // The "Other" series: the same muted grey a dimmed series takes, so it sits back the whole time.
    other: "#262626",
    // The muted grey as a see-through veil, so the equaliser shows through a muted bar; over the plain card it reads
    // as `idle`.
    veil: "rgb(255 255 255 / 0.1)",
    up: "#3fb950",
    down: "#f85149",
    // The two models of a comparison, as the comparison page's radar colours them.
    first: "#6b8fff",
    second: "#3fbf7f",
  },
  light: {
    background: "#fbfbfb",
    text: "#161616",
    muted: "#3a3a3a",
    faint: "#6b6b6b",
    line: "#0000001a",
    dot: "#e0e0e0",
    meter: "#3a3a3a",
    idle: "#e2e2e2",
    track: "#eeeeee",
    accent: "#3b5cf6",
    mark: "#c8c8c8",
    lead: "#3b5cf6",
    highlight: "#161616",
    spotlight: "",
    other: "#e2e2e2",
    veil: "rgb(0 0 0 / 0.1)",
    up: "#1a7f37",
    down: "#cf222e",
    first: "#294bdb",
    second: "#159447",
  },
}

type Palette = (typeof palettes)["dark"]

/** The colour the Leader style takes: the leading series' colour, or the site's accent for a ranked list. */


// The leading series: the first, or on a card about one column, the named series with the most in it.
function leaderIndex(chart: Extract<ShareChart, { kind: "stacked" }>) {
  const column = chart.day === undefined ? undefined : chart.columns[chart.day]
  if (!column) return 0
  return chart.series.reduce(
    (best, item, index) =>
      item.key !== "other" && (column.values[index] ?? 0) > (column.values[best] ?? 0) ? index : best,
    0,
  )
}

// The Leader style: the dark card, where only the winner keeps its colour. The other series turn to greys, the dot
// grid takes a faint tint of the winner's colour, the equaliser plays in it, and the headline sets the winner's name
// and the big number in it.
// A dark or light card: the "Other" series takes the palette's grey.
function themed(card: ShareCard, colors: Palette) {
  if (card.chart.kind !== "stacked") return { colors, card }
  const series = card.chart.series.map((item) => (item.key === "other" ? { ...item, color: colors.other } : item))
  return { colors, card: { ...card, chart: { ...card.chart, series } } }
}

function leaderLook(card: ShareCard): { colors: Palette; card: ShareCard } {
  const color = leaderColor(card)
  const base = palettes.dark
  const grey = (amount: number) => hex(base.background, "#ffffff", amount)
  const colors: Palette = {
    ...base,
    dot: hex(base.background, color, 0.2),
    meter: color,
    accent: grey(0.3),
    lead: color,
    highlight: color,
    spotlight: "#ffffff",
  }
  if (card.chart.kind !== "stacked") return { colors, card }
  const steps = [1, 0.36, 0.29, 0.23, 0.19, 0.16]
  const lead = leaderIndex(card.chart)
"#;
