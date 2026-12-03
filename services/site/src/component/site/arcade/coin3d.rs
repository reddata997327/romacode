//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/coin3d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { anomalyMark } from "./anomaly-mark"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type CoinPose = String /* {
  /** Centre, in stage pixels. 
  x: number
  y: number
  /** Diameter, in stage pixels. 
  size: number
  /** The CSS coin's rotations, in degrees: rotateX(tilt) rotateY(turn) rotateZ(spin). 
  tilt: number
  turn: number
  spin: number
  /** A lean in the screen plane, in degrees (clockwise), applied last: lines it up with the slit. 
  roll?: number
  /** 0 lit, 1 in the dark of the slot. 
  dim: number
  visible: boolean
  /** How close it is to the coin door, 0–1: the door's contact shadow and the slot lamp's light. 
  near: number
  /** The slot lamp, in stage pixels. 
  lamp: { x: number */; // original: type CoinPose = {
  /** Centre, in stage pixels. 
  x: number
  y: number
  /** Diameter, in stage pixels. 
  size: number
  /** The CSS coin's rotations, in degrees: rotateX(tilt) rotateY(turn) rotateZ(spin). 
  tilt: number
  turn: number
  spin: number
  /** A lean in the screen plane, in degrees (clockwise), applied last: lines it up with the slit. 
  roll?: number
  /** 0 lit, 1 in the dark of the slot. 
  dim: number
  visible: boolean
  /** How close it is to the coin door, 0–1: the door's contact shadow and the slot lamp's light. 
  near: number
  /** The slot lamp, in stage pixels. 
  lamp: { x: number
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoinLight {
    pub color: String /* [number, number, number] */,
    pub intensity: f64,
    pub direction: String /* [number, number, number] */,
    pub ambient: f64,
    pub tint: f64,
    pub glow: f64,
    pub rim: f64,
}
// Original TypeScript signature (async in the original).
pub fn createCoinLayer(_canvas: HTMLCanvasElement, _onLoad: String /* () => void */) {
    // const {
    //     ACESFilmicToneMapping,
    //     CanvasTexture,
    //     CircleGeometry,
    //     Color,
    //     CylinderGeometry,
    //     DirectionalLight,
    //     EquirectangularReflectionMapping,
    //     Euler,
    //     Group,
    //     LatheGeometry,
    //     Mesh,
    //     MeshBasicMaterial,
    //     MeshPhysicalMaterial,
    //     PerspectiveCamera,
    //     PlaneGeometry,
    //     PMREMGenerator,
    //     PointLight,
    //     Quaternion,
    //     RepeatWrapping,
    //     Scene,
    //     SRGBColorSpace,
    //     TextureLoader,
    //     Vector2,
    //     Vector3,
    //     WebGLRenderer,
    //   } = await import("three")
    //   const { RoomEnvironment } = await import("three/examples/jsm/environments/RoomEnvironment.js")
    //
    //   const renderer = new WebGLRenderer({ canvas, alpha: true, antialias: true, powerPreference: "low-power" })
    //   renderer.outputColorSpace = SRGBColorSpace
    //   renderer.toneMapping = ACESFilmicToneMapping
    //   renderer.setClearColor(0x000000, 0)
    //   renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2))
    //   const anisotropy = renderer.capabilities.getMaxAnisotropy()
    //
    //   const scene = new Scene()
    //   const pmrem = new PMREMGenerator(renderer)
    //   // A neutral studio until the room still has loaded, then the room itself.
    //   const studio = pmrem.fromScene(new RoomEnvironment(), 0.04).texture
    //   scene.environment = studio
    //   scene.environmentIntensity = 0.35
    //   const disposables: { dispose: () => void }[] = [pmrem, studio, renderer]
    //   new TextureLoader().load("/arcade404/scene-neutral-960.webp", (texture) => {
    //     texture.mapping = EquirectangularReflectionMapping
    //     texture.colorSpace = SRGBColorSpace
    //     const room = pmrem.fromEquirectangular(texture).texture
    //     texture.dispose()
    //     disposables.push(room)
    //     scene.environment = room
    //     roomLoaded = true
    //     scene.environmentIntensity = ambient
    //     onLoad()
    //   })
    //
    //   // The painting's light: moonlight from the window high on the right, a little behind
}
pub type CoinLayer = String /* Awaited<ReturnType<typeof createCoinLayer>> */; // original: type CoinLayer = Awaited<ReturnType<typeof createCoinLayer>>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The hybrid 404's token: a silver arcade token stamped with the Anomaly mark, drawn with three.js
 * in a transparent canvas over the painted stills. The image version still decides where the coin
 * is and how it is turned (its 2D pose, in stage pixels); this only draws it. It reflects the room
 * still itself (as an environment map), takes its key light from the painting's moonlit window, the
 * cabinet screen's glow from above and, near the door, the slot lamp. Loaded on demand, so three.js
 * never blocks the first paint.
 */

 y: number }
}

/** The coin's light (404 arcade › Coin › Light), matched to the room's moon beam by default. */
 the cabinet
  // screen's glow from above and in front; the slot lamp once the coin is at the door.
  const moon = new DirectionalLight(0xf2f5f8, 2.4)
  moon.position.set(0.7, 1, -0.35)
  const glow = new DirectionalLight(0xc8e6e0, 0.7)
  glow.position.set(-0.1, 0.8, 0.9)
  const lamp = new PointLight(0xdcefeb, 0, 0, 1.6)
  const rim = new DirectionalLight(0xbfd8ff, 0)
  rim.position.set(-0.6, 0.35, -1)
  scene.add(moon, glow, lamp, rim)
  let roomLoaded = false
  let ambient = 2.4

  const token = silverToken()
  scene.add(token.group, token.floorShadow, token.doorShadow)

  // One stage pixel is one unit on the z = 0 plane; y points up, so stage y is negated.
  const fov = 20
  const camera = new PerspectiveCamera(fov, 1, 1, 10000)
  // The coin's axis is its local y; turn it to face the camera, like the CSS coin at rest.
  const base = new Quaternion().setFromEuler(new Euler(Math.PI / 2, 0, 0))
  const face = new Quaternion()
  const radians = Math.PI / 180

  const silver = token.materials.map((material) => material.color.clone())
  const brass = new Color(0xd6b06a)

  return {
    /** Relights the coin (live from the Settings sliders). */
    setLight(light: CoinLight) {
      moon.color.setRGB(...light.color)
      moon.intensity = light.intensity
      moon.position.set(...light.direction)
      ambient = light.ambient
      if (roomLoaded) scene.environmentIntensity = ambient
      glow.intensity = 0.3 * light.ambient
      rim.intensity = light.rim
      token.materials.forEach((material, index) => {
        material.color.copy(silver[index]).lerp(brass, light.tint)
        material.emissive.setRGB(...light.color).multiplyScalar(light.glow * 0.5)
      })
    },
    resize(width: number, height: number) {
      renderer.setSize(width, height, false)
      const distance = height / 2 / Math.tan((fov / 2) * radians)
      camera.aspect = width / height
      camera.near = distance / 20
      camera.far = distance * 20
      camera.position.set(width / 2, -height / 2, distance)
      camera.lookAt(width / 2, -height / 2, 0)
      camera.updateProjectionMatrix()
    },
    draw(pose: CoinPose) {
      const visible = pose.visible && pose.size > 0.5
      for (const object of [token.group, token.floorShadow, token.doorShadow]) object.visible = visible
      if (visible) {
        const radius = pose.size / 2
        // CSS's y points down, so its X and Z rotations turn the other way here.
        face.setFromEuler(new Euler(-pose.tilt * radians, pose.turn * radians, -pose.spin * radians, "XYZ"))
        // CSS's clockwise is clockwise on screen; three's z points at the camera, so it is negated.
        if (pose.roll) face.premultiply(new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), -pose.roll * radians))
        token.group.quaternion.copy(face).multiply(base)
        token.group.position.set(pose.x, -pose.y, 0)
        token.group.scale.setScalar(radius)
        // On the floor: a soft shadow in the coin's own plane, just below it.
        const lying = Math.min(1, Math.max(0, (pose.tilt - 30) / 40))
        token.floorShadow.quaternion.copy(face)
        token.floorShadow.position.set(pose.x - radius * 0.12, -pose.y - radius * 0.14, -radius * 0.4)
        token.floorShadow.scale.setScalar(pose.size * 1.35)
        token.floorShadow.material.opacity = 0.55 * lying * (1 - pose.near) * (1 - pose.dim)
        // At the door: its shadow on the door, cast down and to the left by the moonlight, closing in
        // and darkening as the coin reaches the slot.
        const gap = radius * (0.5 - 0.35 * pose.near)
        token.doorShadow.position.set(pose.x - gap * 0.7, -pose.y - gap, -radius * 1.5)
        token.doorShadow.scale.setScalar(pose.size * (1.5 - 0.25 * pose.near))
        token.doorShadow.material.opacity = 0.6 * pose.near * (1 - pose.dim * 0.5)
        lamp.position.set(pose.lamp.x, -pose.lamp.y, radius * 3)
        lamp.intensity = pose.near * 1.2 * radius * radius
      }
      renderer.toneMappingExposure = 1.1 * (1 - pose.dim * 0.8)
      renderer.render(scene, camera)
    },
    dispose() {
      token.dispose()
      for (const item of disposables) item.dispose()
    },
  }

  /** The token, radius 1 and 0.15 thick (a 25 mm, 1.9 mm token), with its two contact shadows. */
  function silverToken() {
    const owned: { dispose: () => void }[] = []
    const keep = <T extends { dispose: () => void }>(value: T) => {
      owned.push(value)
      return value
    }
    const texture = (source: HTMLCanvasElement, colour = false) => {
      const result = keep(new CanvasTexture(source))
      result.anisotropy = anisotropy
      if (colour) result.colorSpace = SRGBColorSpace
      return result
    }
    const group = new Group()

    // The face: the mark and a bead ring, raised from a satin field. Polished where
    // raised, duller and finely scratched in the field.
    const relief = faceCanvas("#000", "#fff", 3)
    const colour = faceCanvas("#c4c8cc", "#f2f4f6", 1.5)
    const rough = faceCanvas("#6c6c6c", "#383838", 1.5)
    scratch(rough)
    const faceMaterial = keep(
      new MeshPhysicalMaterial({
        color: 0xffffff,
        map: texture(colour, true),
        metalness: 1,
        roughness: 1,
        roughnessMap: texture(rough),
        bumpMap: texture(relief),
        bumpScale: 2.2,
        clearcoat:"#;
