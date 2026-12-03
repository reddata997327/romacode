//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade3d/cabinet.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SizeItem {
    pub width: String,
    pub height: String,
    pub depth: String,
}

pub fn size() -> Vec<SizeItem> {
    vec![
        SizeItem { width: 0.67, height: 1.8, depth: 0.76 },
    ]
}
pub const parts_SOURCE: &str = r#"(() => {
  const doorZ = z(0.76) - inset
  const bottom = new Vector3(0, 1.0, z(0.625))
  const top = new Vector3(0, 1.425, z(0.493))
  const along = top.clone().sub(bottom).normalize()
  const normal = new Vector3(0, -along.z, along.y).normalize()
  const glassWidth = 0.5
  // The DOM screen's aspect (geometry.ts glass: 1208 × 813).
  const glassHeight = (glassWidth * 813) / 1208
  // Proud of the bezel surface, so the bezel needs no hole.
  const centre = bottom
    .clone()
    .lerp(top, 0.53)
    .addScaledVector(normal, 0.004 - inset)
  return {
    doorZ,
    /** The lower front's plane, where the painted cabinet's front-left floor corner is. */
    frontZ: doorZ + 0.006,
    slot: new Vector3(0, 0.63, doorZ + 0.012),
    coinReturn: new Vector3(0, 0.469, doorZ),
    glass: { centre, normal, up: along, width: glassWidth, height: glassHeight },
    marquee: { bottom: new Vector3(0, 1.62, z(0.633)), top: new Vector3(0, 1.795, z(0.591)) },
  }
})()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CabinetParts = String /* typeof parts */; // original: type CabinetParts = typeof parts
pub type Cabinet = String /* {
  group: Group
  /** Anchors in cabinet space: the coin door's plane, the slot, the coin return, the glass, the marquee. 
  parts: CabinetParts
  size: { width: number */; // original: type Cabinet = {
  group: Group
  /** Anchors in cabinet space: the coin door's plane, the slot, the coin return, the glass, the marquee. 
  parts: CabinetParts
  size: { width: number
// Original TypeScript signature (returns Cabinet).
pub fn createCabinet(_textures: TextureLoader, _anisotropy: f64, _shadows: bool) {
    // const disposables: { dispose: () => void }[] = []
    //   const keep = <T extends { dispose: () => void }>(value: T) => {
    //     disposables.push(value)
    //     return value
    //   }
    //   const load = (url: string, color = true) => {
    //     const texture = keep(textures.load(url))
    //     if (color) texture.colorSpace = SRGBColorSpace
    //     texture.anisotropy = anisotropy
    //     return texture
    //   }
    //   const group = new Group()
    //   const add = <T extends Object3D>(object: T) => {
    //     group.add(object)
    //     return object
    //   }
    //
    //   // ——— Materials ———
    //
    //   const paintTile = load("/arcade3d/cabinet-paint.webp")
    //   paintTile.wrapS = paintTile.wrapT = RepeatWrapping
    //   const grain = keep(grainTexture())
    //   grain.wrapS = grain.wrapT = RepeatWrapping
    //   const weathered = (options: ConstructorParameters<typeof MeshStandardMaterial>[0], amount = 1, fade = 0) =>
    //     keep(
    //       weather(
    //         new MeshStandardMaterial({ roughnessMap: grain, envMapIntensity: 0.35, ...options }),
    //         paintTile,
    //         amount,
    //         fade,
    //       ),
    //     )
    //
    //   const frontMap = load("/arcade3d/cabinet-front.webp")
    //   const doorMap = load("/arcade3d/cabinet-door.webp")
    //   const panelMap = load("/arcade3d/cabinet-panel.webp")
    //   const bezelMap = load("/arcade3d/cabinet-bezel.webp")
    //   const marqueeMap = load("/arcade3d/cabinet-marquee.webp")
    //   const sideMap = load("/arcade3d/cabinet-side.webp")
    //   // The side art was traced at 0.612 m deep
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The cabinet. Its proportions come from the painted round-8 scene, solved as a camera match
 * (perspective/solve.py): 0.67 m wide, 0.76 m deep at the base, 1.8 m tall; the side profile is
 * traced from the FLORA side view and stretched to that depth. It is symmetric about x = 0, stands
 * on y = 0 and faces +z. Surfaces carry the FLORA reference art (front, coin door, panel, bezel,
 * marquee, side) by planar projection, weathered in the shader with a shared paint tile, dust on
 * upward faces and grime near the floor. The coin door, controls, bezel, marquee retainers and
 * screws are real geometry.
 */

const half = size.width / 2
const panel = 0.018
const inner = half - panel
const back = -0.38
const z = (fromBack: number) => back + fromBack

// The side profile (distance from the back, height): floor to top along the front.
const frontProfile: [number, number][] = [
  [0.76, 0],
  [0.76, 0.749],
  [0.84, 0.806],
  [0.857, 0.912],
  [0.625, 1.0],
  [0.493, 1.425],
  [0.514, 1.46],
  [0.571, 1.49],
  [0.621, 1.585],
  [0.633, 1.62],
  [0.591, 1.795],
]
const profile: [number, number][] = [...frontProfile, [0, 1.65], [0, 0]].map(([d, y]) => [z(d), y])
const kick = { height: 0.1, depth: 0.03 }
const inset = 0.006

/** The slot, coin return and glass, in cabinet space, for the stage's camera and the coin. */
 height: number; depth: number }
  /** A GLB cabinet's own screen mesh (0–1 UVs), which takes the CRT material; the procedural one has none. */
  screen?: Mesh
  /** Everything a pointer can hit to mean "the cabinet". */
  body: Mesh[]
  /** Lamps: power 0–1 (after the credit), the edge colour and its intensity. */
  setPower: (value: number, edge: Color, edges: number) => void
  dispose: () => void
}

 the profile is stretched to 0.76 m, and so is it.
  sideMap.repeat.set(1 / 0.864, 1 / 1.8)
  sideMap.offset.set(-back / 0.864, 0)

  const front = weathered({ map: frontMap, roughness: 0.7, metalness: 0.05 }, 1.2, 0.12)
  const door = weathered({ map: doorMap, roughness: 0.72, metalness: 0.08 }, 1.1, 0.1)
  const plain = weathered({ map: paintTile, color: 0x9aa3c0, roughness: 0.8 }, 1.4)
  const side = weathered({ map: sideMap, roughness: 0.74 }, 1.6, 0.3)
  const panelTop = weathered({ map: panelMap, roughness: 0.55, metalness: 0.15 }, 0.6)
  const bezel = weathered({ map: bezelMap, roughness: 0.35, metalness: 0.05, envMapIntensity: 0.6 }, 0.4)
  const rubber = weathered({ color: 0x0a0b0f, roughness: 0.92 }, 1.4)
  // The T-molding, scuffed and chipped like everything else.
  const molding = weathered({ color: 0x3f86e8, roughness: 0.4, envMapIntensity: 0.6 }, 0.9, 0.15)
  const steel = keep(
    new MeshStandardMaterial({ color: 0x1a1d25, metalness: 0.75, roughness: 0.48, roughnessMap: grain }),
  )
  const chrome = keep(new MeshStandardMaterial({ color: 0xb8bfcc, metalness: 1, roughness: 0.28, roughnessMap: grain }))
  const rust = keep(new MeshStandardMaterial({ color: 0x6d5444, metalness: 0.6, roughness: 0.62, roughnessMap: grain }))
  const black = keep(new MeshBasicMaterial({ color: 0x010102 }))
  const plastic = keep(
    new MeshPhysicalMaterial({ color: 0x07080b, roughness: 0.28, clearcoat: 0.8, clearcoatRoughness: 0.3 }),
  )
  const slotLamp = keep(
    new MeshStandardMaterial({ color: 0x0a0f1c, emissive: 0x2f7bff, emissiveIntensity: 0.4, roughness: 0.4 }),
  )
  const marqueeMaterial = keep(
    new MeshStandardMaterial({
      color: 0x0b0f18,
      emissive: 0xffffff,
      emissiveMap: marqueeMap,
      emissiveIntensity: 0,
      map: marqueeMap,
      roughness: 0.25,
      envMapIntensity: 0.6,
    }),
  )

  // ——— Shell ———

  // Side panels: the profile extruded by the panel thickness, beveled, the bevel and edge carrying
  // the T-molding. The right panel mirrors the left exactly.
  const sideShape = new Shape(profile.map(([pz, py]) => new Vector2(pz, py)))
  const sideGeometry = keep(
    new ExtrudeGeometry(sideShape, {
      depth: panel - 0.006,
      bevelEnabled: true,
      bevelThickness: 0.003,
      bevelSize: 0.004,
      bevelSegments: 3,
    }),
  )
  const sides = [-1, 1].map((sign) => {
    const mesh = add(new Mesh(sideGeometry, [side, molding]))
    mesh.rotation.y = -Math.PI / 2
    mesh.position.x = sign * (inner + 0.003)
    if (sign === 1) mesh.scale.x = -1
    return mesh
  })

  // The front, as strips across the inner width, each with its own art.
  const across = (x: number) => (x + inner) / (inner * 2)
  const span = (
    points: [number, number][],
    material: Material,
    uv: (x: number, y: number, t: number) => [number, number],
    set = inset,
  ) =>
    add(
      new Mesh(
        keep(
          strip(
            points.map(([d, y]) => [z(d), y]),
            set,
            uv,
          ),
        ),
        material,
      ),
    )
  const frontUv = (x: number, y: number): [number, number] => [(x + half) / size.width, y / size.height]
  // The coin-door art covers the lower front, floor to the panel (its own measured layout).
  const doorUv = (x: number, y: number): [number, number] => [across(x), y / 0.749]

  const kickFace = span(
    [
      [0.76 - kick.depth, 0],
      [0.76 - kick.depth, kick.height],
    ],
    rubber,
    doorUv,
  )
  const kickTop = span(
    [
      [0.76 - kick.depth, kick.height],
      [0.76, kick.height],
    ],
    door,
    doorUv,
  )
  const lower = span(
    [
      [0.76, kick.height],
      [0.76, 0.749],
    ],
    door,
    doorUv,
  )
  const upper = span(
    [
      [0.76, 0.749],
      [0.84, 0.806],
      [0.857, 0.912],
    ],
    front,
    frontUv,
  )
  const controls = span(
    [
      [0.857, 0.912],
      [0.625, 1.0],
    ],
    panelTop,
    (x, _y, t) => [across(x), 1 - t],
  )
  const bezelFace = span(
    [
      [0.625, 1.0],
      [0.493, 1.425],
    ],
    bezel,
    (x, _y, t) => [across(x), t],
  )
  const speaker = span(
    [
      [0.493, 1.425],
      [0.514, 1.46],
      [0.571, 1.49],
      [0.621, 1.585],
      [0.633, 1.62],
    ],
    fron"#;
