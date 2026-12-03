//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/geometry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import screenMask from "./screen-mask.json"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Rect = String /* { x: number */; // original: type Rect = { x: number
pub type Point = String /* { x: number */; // original: type Point = { x: number
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FrontItem {
    pub x: String,
    pub y: String,
    pub w: String,
    pub h: String,
}

pub fn front() -> Vec<FrontItem> {
    vec![
        FrontItem { x: 0, y: 0, w: 3072, h: 5504 },
    ]
}
pub const scene_SOURCE: &str = r#"{
  x: 1530 - 1416 * sceneScale,
  y: 3558 - 918 * sceneScale,
  w: 2752 * sceneScale,
  h: 1536 * sceneScale,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const coinHome_SOURCE: &str = r#"fromScene(1628, 1295)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const coinSize: i64 = 72;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FaceplateItem {
    pub x: String,
    pub y: String,
    pub w: String,
    pub h: String,
}

pub fn faceplate() -> Vec<FaceplateItem> {
    vec![
        FaceplateItem { x: 1430, y: 3448, w: 202, h: 214 },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlitItem {
    pub x: String,
    pub y: String,
}

pub fn slit() -> Vec<SlitItem> {
    vec![
        SlitItem { x: 1530, y: 3558 },
    ]
}
pub const cabinetZone_SOURCE: &str = r#"(() => {
  const a = fromScene(1105, 414)
  const b = fromScene(1680, 1234)
  return { x: a.x, y: a.y, w: b.x - a.x, h: b.y - a.y }
})()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlassItem {
    pub x: String,
    pub y: String,
    pub w: String,
    pub h: String,
}

pub fn glass() -> Vec<GlassItem> {
    vec![
        GlassItem { x: 921, y: 1751, w: 1230, h: 840 },
    ]
}
pub const slotCloseup_SOURCE: &str = r#"{
  x: scene.x + 1160 * sceneScale,
  y: scene.y + 700 * sceneScale,
  w: 512 * sceneScale,
  h: 384 * sceneScale,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const slotSlit_SOURCE: &str = r#"fromScene(1416.3, 921.5)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const slotCoinSize: i64 = 104;
pub const scenePixel_SOURCE: &str = r#"sceneScale"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sceneGlass_SOURCE: &str = r#"[
  fromScene(1254.6, 585.4),
  fromScene(1435.6, 589.6),
  fromScene(1457.4, 741),
  fromScene(1274.8, 741),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const frontGlass_SOURCE: &str = r#"[
  { x: glass.x, y: glass.y },
  { x: glass.x + glass.w, y: glass.y },
  { x: glass.x + glass.w, y: glass.y + glass.h },
  { x: glass.x, y: glass.y + glass.h },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const cabinetCentre: i64 = 1355;
pub const framing_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const plateMask_SOURCE: &str = r#"screenMask.plate.points as [number, number][]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const roomMask_SOURCE: &str = r#"(screenMask.room.points as [number, number][]).map(([x, y]) => fromScene(x, y))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const glassClip_SOURCE: &str = r#"`polygon(${plateMask
  .map(([x, y]) => `${(((x - glass.x) / glass.w) * 100).toFixed(3)}% ${(((y - glass.y) / glass.h) * 100).toFixed(3)}%`)
  .join(", ")})`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * One shared coordinate space for the arcade 404: "world" units are pixels of the straight-on
 * cabinet plate (front-3072, 3072×5504). Every other layer is registered into it from
 * measurements taken on the generated images, so the camera can move continuously across them.
 */

 y: number; w: number; h: number }
 y: number }

// The room shot (scene-2752, 2752×1536 px) is registered on the coin slot: its slot plate centre
// (1416, 918 px) sits on the front plate's slit (1530, 3558), and one scene pixel spans 6.58 world
// units (the mean of the slot-plate and door-width ratios, 0.159 and 0.146).
const sceneScale = 6.58
const fromScene = (x: number, y: number): Point => ({ x: scene.x + x * sceneScale, y: scene.y + y * sceneScale })

// The token lies on the floor where the scene painted one (1628, 1295 px, since removed). 25 mm is
// 1.4% of the 1.8 m cabinet (~4450 world units tall), and fits the 80-unit slit: 72 units.
// The coin door, cut from the front plate: the slot faceplate (overlaid above the coin so the coin
// can slide in behind it) and its slit.
// Dropping the coin anywhere on the cabinet (in the scene's perspective) starts the zoom to the door.
// The CRT glass on the front plate: the box round the painted opening traced by
// arcade-layers/work/screen-mask.py (screen-mask.json), with a pixel to spare. The screen is laid out
// in this box and clipped to the traced opening.
// The hybrid's coin door close-up (slot-neutral-2048: the room shot's 512 × 384 px around the slot,
// upscaled 4×, with the slot plate repainted as a steel plate and slit), its slit and the token's
// size there: about 85% of the slit's length (19 room px).
// Screen pixels per room-shot pixel.
// The same glass as four corners (top-left, top-right, bottom-right, bottom-left): in the room shot,
// where it is painted in perspective (measured on scene-2752), and on the straight-on front plate.
// The hybrid pins its code-drawn screen between the two (homography.ts).
type Quad = [Point, Point, Point, Point]
// The room corners sit on the inside of the bezel's dark lip (re-measured at 15× on poster-2752 and
// scene-neutral-2752, which agree), half a pixel into the lip so no painted glass shows around it.
/** The cabinet's centre line in the room shot, in its pixels (layers.css centres the first paint on it too). */
// Camera framings, as world rectangles to fit into the viewport.
/**
 * The painted glass openings (screen-mask.json): traced from the paintings with sub-pixel accuracy
 * by arcade-layers/work/screen-mask.py, 1.5 px under the bezel lip. `plate` is in front-plate (world)
 * units, `room` in room-shot pixels.
 */
/** The plate's opening as a CSS polygon, relative to the glass box. */"#;
