//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade3d/stage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js"
//   import { drawScreen, glitchDuration, loadCovers, type CanvasScreenState } from "../arcade/screen-canvas"
//   import { createCabinet } from "./cabinet"
//   import { loadGlbCabinet } from "./cabinet-glb"
//   import { dropOutcome } from "../arcade/flow"
//   import { coinRadius, coinThickness, createCoin } from "./coin"
//   import { createCrt } from "./crt"
//   import { createMoonlight } from "./light"
//   import { hsv as hsvChannels, tuning } from "./tuning"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum Quality {
    High,
    Lite,
}
impl Quality {
    pub fn as_str(&self) -> &'static str {
        match self {
            Quality::High => "high",
            Quality::Lite => "lite",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ViewName {
    Wide,
    Door,
    Low,
    Climb,
    Screen,
    Play,
}
impl ViewName {
    pub fn as_str(&self) -> &'static str {
        match self {
            ViewName::Wide => "wide",
            ViewName::Door => "door",
            ViewName::Low => "low",
            ViewName::Climb => "climb",
            ViewName::Screen => "screen",
            ViewName::Play => "play",
        }
    }
}
pub type ScreenLook = String /* CanvasScreenState | "play" | "off" */; // original: type ScreenLook = CanvasScreenState | "play" | "off"
pub type Rect = String /* { x: number */; // original: type Rect = { x: number
pub type StageEvents = String /* {
  ready: () => void
  pickup: () => void
  /** The coin was carried over the cabinet */; // original: type StageEvents = {
  ready: () => void
  pickup: () => void
  /** The coin was carried over the cabinet
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StageOptions {
    pub canvas: HTMLCanvasElement,
    pub screen: HTMLElement,
    pub quality: Quality,
    pub reduced: bool,
    pub events: StageEvents,
}
// Original TypeScript signature (async in the original).
pub fn createStage(_options: StageOptions) {
    // const { canvas, events } = options
    //   let quality = options.quality
    //   const renderer = new WebGLRenderer({ canvas, antialias: quality === "high", powerPreference: "high-performance" })
    //   renderer.outputColorSpace = SRGBColorSpace
    //   renderer.toneMapping = ACESFilmicToneMapping
    //   renderer.toneMappingExposure = 1.2
    //   renderer.shadowMap.enabled = quality === "high"
    //   renderer.shadowMap.type = PCFSoftShadowMap
    //   const pixelRatio = () => Math.min(window.devicePixelRatio || 1, quality === "high" ? 2 : 1.25)
    //   renderer.setPixelRatio(pixelRatio())
    //
    //   const scene = new Scene()
    //   const pmrem = new PMREMGenerator(renderer)
    //   const environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture
    //   scene.environment = environment
    //   scene.environmentIntensity = 0.22
    //   // Everything the first frame needs; the page keeps its poster up until all of it has arrived.
    //   const manager = new LoadingManager()
    //   let assetsReady = false
    //   // Loads can finish while the cabinet is still loading (before the loop exists): nudge it only once it does.
    //   let started = false
    //   const nudge = () => started && wake()
    //   manager.onLoad = () => {
    //     assetsReady = true
    //     nudge()
    //   }
    //   const textures = new TextureLoader(manager)
    //   const disposables: { dispose: () => void }[] = [pmrem, environment]
    //   const keep = <T extends { dispose: () => void }>(value: T) => {
    //     disposables.push(value)
    //     return value
    //   }
    //
    //   // ——— The photograph's camera and the room proxy ———
    //
    //   const projector = new PerspectiveCamera(plate.fov, plate.aspect, 0.05, 80)
    //   projector.position.set(0, plate.height, 0)
    //   projector.rotation.x = MathUtils.degToRad(plate.pitch)
    //   projector.updateMatrixWorld()
    //   projector.updateProjectionMatrix()
    //   const projection = new Matrix4().multiplyMatrices(projector.projectionMatrix, projector.matrixWorldInverse)
    //
    //   const floorAt = (u: number, v: number) => {
    //     const point = new Vector3(u * 2 - 1, 1 - v * 2, 0.5).unproject(projector)
    //     const direction = point.sub(projector.position).normalize()
    //     return projector.position.clone().addScaledVector(direction, -projector.position.y / direction.y)
    //   }
    //   const wallZ = floorAt(0.5, 0.68).z - 0.6
    //   const wallAt = (u: number, v: number) => {
    //     const point = new Vector3(u * 2 - 1, 1 - v * 2, 0.5).unproject(projector)
    //     const direction = point.sub(projector.position).normalize()
    //     return projector.position.clone().addScaledVector(direction, (wallZ - projector.position.z) / direction.z)
    //   }
    //
    //   const roomMap = textures.load(
    //     window.innerWidth * (window.devicePixelRatio || 1) > 2200 && quality === "high"
    //       ? "/arcade3d/room-2752.webp"
    //       : "/arcade3d/room-1600.webp",
    //     () => {
    //       roomReady = true
    // // ... (truncated 544 lines)
}
pub type Stage = String /* Awaited<ReturnType<typeof createStage>> */; // original: type Stage = Awaited<ReturnType<typeof createStage>>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The 3D arcade: a FLORA-generated photograph of the empty room projected onto a simple proxy of
 * it from the camera that took it (so the camera can move and the room keeps its perspective), the
 * modelled cabinet standing where the photographed one stood, a moonlight shaft with dust in it,
 * and a token to drag into the coin slot. The page (arcade3d.tsx) owns the story; this owns the
 * world, the camera and the coin.
 */

const hsv = (hue: number, saturation: number) => new Color().setRGB(...hsvChannels(hue, saturation), SRGBColorSpace)

 y: number; w: number; h: number }

 the camera is on its way to the coin door. */
  approach: () => void
  /** The coin is in the slot and gone: a credit. */
  insert: () => void
  /** The coin starts sliding in (for the sound), whether it will be accepted or not. */
  slide: () => void
  land: () => void
  slow: () => void
}

// The photograph's camera, solved from the painted round-8 cabinet (perspective/solve.py): its
// verticals are parallel (no pitch beyond a 0.63° tilt that puts the horizon 42 px below centre),
// a 22.6° vertical field of view (a long lens), eye height 0.92 m, the cabinet 8.4 m away.
const plate = { aspect: 2752 / 1536, fov: 22.614, height: 0.918, pitch: 0.63 }
// The painted cabinet's front-left floor corner (camera at the origin, looking down -z) and yaw.
const placement = { corner: new Vector3(-0.2137, 0, -8.3567), turn: 26.487 }
// The token's resting place on the floor (plate uv), where the photographed coin lay.
const coinHome = { u: 0.585, v: 0.842 }
// The window and the patch of floor its light falls on (plate uv), for the shaft and the moon.
const windowRect = { u0: 0.604, u1: 0.754, v0: 0.006, v1: 0.16 }
const floorPatch = { u0: 0.4, u1: 0.64, v0: 0.74, v1: 0.87 }
const dark = [0.012, 0.02, 0.045] as const

type Pose = { position: Vector3; target: Vector3; up: Vector3 }
type CoinMode = "rest" | "held" | "anim" | "gone"



  // Into the slit edge-on, then in through the door, gone: a credit.
  const slideIn = () => {
    coinMode = "anim"
    const start = coin.position.clone()
    const startQuaternion = coin.quaternion.clone()
    const edgeOn = new Quaternion().setFromUnitVectors(new Vector3(0, 1, 0), right3)
    const mouth = slotPoint()
    const inside = mouth.clone().addScaledVector(facing, -0.05)
    animation = {
      start: performance.now(),
      durations: options.reduced ? [1, 1] : [170, 340],
      steps: [
        (t) => {
          const e = 1 - Math.pow(1 - t, 3)
          coin.position.lerpVectors(start, mouth, e)
          coin.quaternion.slerpQuaternions(startQuaternion, edgeOn, e)
          if (t >= 1) events.slide()
        },
        (t) => {
          coin.position.lerpVectors(mouth, inside, t * t)
          coin.quaternion.copy(edgeOn)
        },
      ],
      done: () => {
        coin.visible = false
        coinMode = "gone"
        events.insert()
      },
    }
    wake()
  }

  // Let go away from the machine: the coin settles back where it lay, in a short arc.
  const settleHome = () => {
    coinMode = "anim"
    const start = coin.position.clone()
    const startQuaternion = coin.quaternion.clone()
    const rest = new Quaternion().setFromAxisAngle(new Vector3(0, 1, 0), homeTurn)
    animation = {
      start: performance.now(),
      durations: [options.reduced ? 1 : 520],
      steps: [
        (t) => {
          const e = t < 0.8 ? (t / 0.8) ** 2 : 1 - Math.sin(((t - 0.8) / 0.2) * Math.PI) * 0.03
          coin.position
            .lerpVectors(start, home, Math.min(1, e))
            .add(new Vector3(0, Math.sin(Math.min(1, t / 0.8) * Math.PI) * 0.12, 0))
          coin.quaternion.slerpQuaternions(startQuaternion, rest, Math.min(1, t * 1.4))
        },
      ],
      done: () => {
        coin.position.copy(home)
        coin.quaternion.copy(rest)
        coinMode = "rest"
        events.land()
      },
    }
    wake()
  }

  // The coin's soft shadow on whatever is behind or under it: the door while at the door, else the floor.
  const placeCoinShadow = () => {
    const shadow = token.shadow
    if (!coin.visible) {
      shadow.visible = false
      return
    }
    shadow.visible = true
    const front = local(0, 0, parts.doorZ + 0.0075)
    const toDoor = coin.position.clone().sub(front).dot(facing)
    if (holdAtDoor && coinMode !== "rest" && toDoor > -0.01 && toDoor < 0.4) {
      shadow.position.copy(coin.position).addScaledVector(facing, -toDoor + 0.001)
      shadow.lookAt(shadow.position.clone().add(facing))
      shadow.scale.setScalar(coinRadius * (3 + toDoor * 30))
      ;(shadow.material as MeshBasicMaterial).opacity = 0.55 * (1 - smoothstep(0, 0.25, toDoor))
      return
    }
    const height = Math.max(0, coin.position.y - coinThickness / 2)
    shadow.position.set(coin.position.x, 0.003, coin.position.z)
    shadow.rotation.set(-Math.PI / 2, 0, 0)
    shadow.scale.setScalar(coinRadius * (2.6 + height * 12))
    ;(shadow.material as MeshBasicMaterial).opacity = 0.5 * (1 - smoothstep(0, 1.2, height))
  }

  const stepAnimation = (now: number) => {
    if (!animation) return
    let elapsed = now - animation.start
    for (const [index, duration] of animation.durations.entries()) {
      if (elapsed < duration) return animation.steps[index](elapsed / duration)
      animation.steps[index](1)
      elapsed -= duration
    }
    const done = animation.done
    animation = undefined
    done()
  }

  // ——— Quality ———

  // "auto" keeps what the page chose (high, or lite on phones); the panel can force a level.
  let qualityLevel: "high" | "medium" | "low" = quality === "high" ? "high" : "medium"
  let appliedQuality = ""
  const applyQuality = () => {
    const setting = tuning.quality
    const level = setting === "auto" ? (quality === "high" ? "high" : "medium") : setting
    if (level === appliedQuality) return
    appliedQuality = level
    qualityLevel = level
    const shadows = level === "high"
    renderer.shadowMap.enabled = shadows
    moon.c"#;
