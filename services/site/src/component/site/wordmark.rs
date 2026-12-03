//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/wordmark.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { washStartTime } from "./entrance"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SLOT: i64 = 30;
pub const letters_SOURCE: &str = r#"[...WORD]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn wordmarkTiming(_speed: f64) {
    // const letter = ENTRANCE.letter / speed
    //   const stagger = ENTRANCE.stagger / speed
    //   return { letter, stagger, end: stagger * (letters.length - 1) + letter + ENTRANCE.node }
}
pub fn wordmark(_svg: SVGSVGElement, _options________entrance___draw_____hatch_only_____off______speed__number_____play__boolean_____t___key__Phrase__params__Record_string__string______string_____onOrder____reordered__boolean_____void________________When_the_entrance_plays__as_the_mark_comes_into_view__the_default___at_once__Settings_changed________its_style_or_speed_after_it_had_played___or_not_again__it_has_played____onPlay__hears_it_start______________start____view_____now_____played______onPlay_________void____: String) {
    // const stage = svg.querySelector<SVGGElement>('[data-slot="stage"]')!
    //   const groups = letters.map(
    //     (_, index) => stage.querySelector<SVGGElement>(`[data-slot="letter"][data-letter="${index}"]`)!,
    //   )
    //   const status = svg.parentElement?.querySelector<HTMLElement>('[data-slot="sr-only"][role="status"]')
    //   const timing = wordmarkTiming(options.speed)
    //   // The entrance: unseen until it starts, then CSS animations while "entering", then the mark.
    //   let phase: "waiting" | "entering" | "done" = "done"
    //   // The letters' order: order[slot] is the letter in that slot.
    //   let order = home
    //   // The letter being dragged with the pointer, or picked up with the keyboard (with the order before
    //   // it moved, for Escape). Where a dragged letter is goes straight to its transform once a frame.
    //   let drag: number | undefined
    //   let grabbed: { letter: number
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The wordmark's shapes on its 234 × 42 drawing grid. "inner" paths are the counters.
const markPaths = [
  { kind: "inner", d: "M18 30H6V18H18V30Z" },
  { kind: "open", d: "M18 12H6V30H18V12ZM24 36H0V6H24V36Z" },
  { kind: "inner", d: "M48 30H36V18H48V30Z" },
  { kind: "open", d: "M36 30H48V12H36V30ZM54 36H36V42H30V6H54V36Z" },
  { kind: "inner", d: "M84 24V30H66V24H84Z" },
  { kind: "open", d: "M84 24H66V30H84V36H60V6H84V24ZM66 18H78V12H66V18Z" },
  { kind: "inner", d: "M108 36H96V18H108V36Z" },
  { kind: "open", d: "M108 12H96V36H90V6H108V12ZM114 36H108V12H114V36Z" },
  { kind: "inner", d: "M144 30H126V18H144V30Z" },
  { kind: "code", d: "M144 12H126V30H144V36H120V6H144V12Z" },
  { kind: "inner", d: "M168 30H156V18H168V30Z" },
  { kind: "code", d: "M168 12H156V30H168V12ZM174 36H150V6H174V36Z" },
  { kind: "inner", d: "M198 30H186V18H198V30Z" },
  { kind: "code", d: "M198 12H186V30H198V12ZM204 36H180V6H198V0H204V36Z" },
  { kind: "inner", d: "M234 24V30H216V24H234Z" },
  { kind: "code", d: "M216 12V18H228V12H216ZM234 24H216V30H234V36H210V6H234V24Z" },
] as const

type Point = [number, number]

// Each path's closed contours as corner points. The paths only use M, H, V and Z with absolute
// coordinates, so the corners are the points those commands land on.
function contoursOf(d: string) {
  const tokens = d.match(/[MHVZ]|-?\d+(?:\.\d+)?/g) ?? []
  const contours: Point[][] = []
  let x = 0
  let y = 0
  for (let index = 0; index < tokens.length; index++) {
    const token = tokens[index]
    if (token === "M") {
      x = Number(tokens[++index])
      y = Number(tokens[++index])
      contours.push([])
    }
    if (token === "H") x = Number(tokens[++index])
    if (token === "V") y = Number(tokens[++index])
    if (token !== "Z") contours[contours.length - 1].push([x, y])
  }
  return contours
}

// Each letter's contours, as the entrance draws them: from the top left corner, clockwise.
const contours = markPaths.flatMap((path, index) =>
  contoursOf(path.d).map((raw) => {
    const points = raw.length > 1 && raw[0].join() === raw.at(-1)?.join() ? raw.slice(0, -1) : raw
    // Clockwise on screen (y down) has a positive shoelace sum.
    const area = points.reduce((sum, [x, y], at) => {
      const next = points[(at + 1) % points.length]
      return sum + x * next[1] - next[0] * y
    }, 0)
    const turned = area < 0 ? [...points].reverse() : points
    const corner = turned.reduce((best, point, at) => {
      const top = turned[best]
      return point[0] + point[1] < top[0] + top[1] || (point[0] + point[1] === top[0] + top[1] && point[1] < top[1])
        ? at
        : best
    }, 0)
    const ordered = [...turned.slice(corner), ...turned.slice(0, corner)]
    const lengths = ordered.map((point, at) => {
      const next = ordered[(at + 1) % ordered.length]
      return Math.abs(next[0] - point[0]) + Math.abs(next[1] - point[1])
    })
    const total = lengths.reduce((sum, length) => sum + length, 0)
    return {
      letter: Math.floor(index / 2),
      d: `M${ordered.map((point) => point.join(" ")).join("L")}Z`,
      // How far round the contour each corner is, 0 to 1.
      corners: ordered.map((point, at) => ({
        point,
        share: lengths.slice(0, at).reduce((sum, length) => sum + length, 0) / total,
      })),
    }
  }),
)

// The entrance's curve, cubic-bezier(0.65, 0, 0.35, 1), as the time at which it reaches `share`, so
// a node can appear as the outline passes it.
const CURVE = [0.65, 0, 0.35, 1] as const
function timeAt(share: number) {
  const bezier = (u: number, a: number, b: number) => 3 * a * u * (1 - u) ** 2 + 3 * b * u ** 2 * (1 - u) + u ** 3
  const search = (low: number, high: number, depth: number): number => {
    const middle = (low + high) / 2
    if (depth === 0) return middle
    return bezier(middle, CURVE[1], CURVE[3]) < share ? search(middle, high, depth - 1) : search(low, middle, depth - 1)
  }
  return bezier(search(0, 1, 24), CURVE[0], CURVE[2])
}

// The word's letters: each one's two paths (counter, then shape), its contours for the entrance,
// and its corners for the optional node points (each with the share of the entrance at which the
// outline reaches it). Letters sit every 30 units: 24 wide with a one-module gap.
const WORD = "romacode"
 at: number }>()
  own.forEach((contour) =>
    contour.corners.forEach((corner) => {
      const key = corner.point.join()
      const at = timeAt(corner.share)
      if ((reached.get(key)?.at ?? 1) > at) reached.set(key, { point: corner.point, at })
    }),
  )
  return {
    char,
    paths: [markPaths[index * 2], markPaths[index * 2 + 1]],
    solid: markPaths[index * 2 + 1],
    traces: own.map((contour) => contour.d),
    corners: [...reached.values()],
  }
})
const home = letters.map((_, index) => index)
// On phones (site.css, max-width 40rem) the word stacks in two lines of COLUMNS letters, "open"
// over "code", scaled up to the full width. The lines are LINE units apart, a letter's full height,
// so the "p" descender ends level with the top of the "d" ascender. They interlock without
// touching in any order: a descender is a letter's left stem and an ascender its right.
const COLUMNS = 4
const LINE = 42
const STACKED = "(max-width: 40rem)"

// The entrance in ms at 1× speed: letter by letter, STAGGER apart, each letter's outline draws
// round from its top left corner while its hatch wipes in from the same corner, over LETTER ms on
// one curve; each node fades in as the outline passes it. CSS animations (site.css) do the motion.
const ENTRANCE = { letter: 700, stagger: 150, node: 150 }
// The share of the mark on screen that starts the entrance.
const ENTRANCE_THRESHOLD = 0.1
// A drag starts once the pointer has moved this many px sideways, more than it has moved down.
const THRESHOLD = 6
// How far past a neighbour's midpoint (in drawing units) the dragged letter goes before it gives way.
const HYSTERESIS = 3

/** The entrance's timing in ms at `speed`: each letter's, the gap "#;
