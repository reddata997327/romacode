//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade3d/light.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const maxDust: i64 = 20000;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MoonlightInput {
    pub window: Vec<Vector3>,
    pub patch: Vec<Vector3>,
    pub quality: String /* "high" | "lite" */,
}
pub type MoonlightFrame = String /* {
  time: number
  /** 0–1: clouds over the moon (1 is clear). 
  cloud: number
  pixelScale: number
  focus: number
  drift: Vector3
  disturb: { position: Vector3 */; // original: type MoonlightFrame = {
  time: number
  /** 0–1: clouds over the moon (1 is clear). 
  cloud: number
  pixelScale: number
  focus: number
  drift: Vector3
  disturb: { position: Vector3
pub type MoonlightLook = String /* {
  color: Color
  shaft: number
  density: number
  softness: number
  pool: number
  dust: { count: number */; // original: type MoonlightLook = {
  color: Color
  shaft: number
  density: number
  softness: number
  pool: number
  dust: { count: number
pub fn createMoonlight(_scene: Scene, _input: MoonlightInput) {
    // const windowCentre = input.window.reduce((sum, point) => sum.add(point), new Vector3()).divideScalar(4)
    //   const basePatchCentre = input.patch.reduce((sum, point) => sum.add(point), new Vector3()).divideScalar(4)
    //   const baseDirection = basePatchCentre.clone().sub(windowCentre).normalize()
    //   /** The default direction as azimuth (around y, degrees) and elevation (below horizontal, degrees). * /
    //   const base = {
    //     azimuth: (Math.atan2(baseDirection.x, -baseDirection.z) * 180) / Math.PI,
    //     elevation: (Math.asin(-baseDirection.y) * 180) / Math.PI,
    //   }
    //   const patch = input.patch.map((point) => point.clone())
    //   const patchCentre = basePatchCentre.clone()
    //
    //   // ——— Shaft: an outer volume and a denser core, each a frustum of four soft sides ———
    //
    //   const shaftMaterial = new ShaderMaterial({
    //     uniforms: {
    //       time: { value: 0 },
    //       strength: { value: 0.42 },
    //       softness: { value: 0.5 },
    //       cloud: { value: 1 },
    //       color: { value: new Color(0.55, 0.7, 1) },
    //     },
    //     vertexShader: /* glsl * / `
    //       varying vec2 vUv
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The moonlight: a volumetric shaft from the window to the floor, the pool of light it leaves there
 * and the dust drifting through it. The shaft's direction and width can be changed live; the dust
 * follows the shaft, because each mote is placed along the shaft's axis rather than in the room.
 */

// Out of every 160 motes, one is a fibre: a longer, curled thread.
const fibreEvery = 160

 velocity: Vector3 }
}

 size: number; speed: number; glint: number; outside: number; dof: number; pointer: number }
}


      varying float vFacing;
      void main() {
        vUv = uv;
        vec4 view = modelViewMatrix * vec4(position, 1.0);
        // Faces seen edge-on would draw hard outlines: fade them with the viewing angle.
        vFacing = abs(dot(normalize(normalMatrix * normal), normalize(-view.xyz)));
        gl_Position = projectionMatrix * view;
      }
    `,
    fragmentShader: /* glsl */ `
      uniform float time;
      uniform float strength;
      uniform float softness;
      uniform float cloud;
      uniform vec3 color;
      varying vec2 vUv;
      varying float vFacing;
      float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
      float noise(vec2 p) {
        vec2 i = floor(p);
        vec2 f = fract(p);
        vec2 u = f * f * (3.0 - 2.0 * f);
        return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
      }
      void main() {
        float edge = pow(sin(vUv.x * 3.14159), mix(0.6, 3.2, softness)) * smoothstep(0.05, 0.7, vFacing);
        float along = mix(1.0, 0.5, vUv.y) * smoothstep(1.0, 0.8, vUv.y) * smoothstep(0.0, 0.06, vUv.y);
        // Slow, drifting density: streaks along the light and blotches crossing it.
        float n = noise(vec2(vUv.x * 7.0 + time * 0.04, vUv.y * 2.5 - time * 0.07)) * 0.6
          + noise(vec2(vUv.x * 19.0 - time * 0.02, vUv.y * 6.0)) * 0.4;
        float streaks = 0.65 + 0.35 * sin(vUv.x * 31.0 + n * 4.0 + time * 0.08);
        float a = edge * along * (0.45 + 0.75 * n) * streaks * strength * cloud;
        gl_FragColor = vec4(color * a, 1.0);
      }
    `,
    transparent: true,
    blending: AdditiveBlending,
    depthWrite: false,
    side: DoubleSide,
    toneMapped: false,
  })
  const outer = new Mesh(new BufferGeometry(), shaftMaterial)
  const core = new Mesh(new BufferGeometry(), shaftMaterial)
  scene.add(outer, core)

  // ——— The pool on the floor ———

  const poolMaterial = new ShaderMaterial({
    uniforms: { color: { value: new Color(0.32, 0.45, 0.8) }, strength: { value: 0.7 }, cloud: { value: 1 } },
    vertexShader: /* glsl */ `
      varying vec2 vUv;
      void main() {
        vUv = uv;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }
    `,
    fragmentShader: /* glsl */ `
      uniform vec3 color;
      uniform float strength;
      uniform float cloud;
      varying vec2 vUv;
      void main() {
        vec2 c = vUv * 2.0 - 1.0;
        float soft = smoothstep(0.92, 0.1, length(c * vec2(1.08, 1.18)));
        gl_FragColor = vec4(color * soft * strength * cloud, 1.0);
      }
    `,
    transparent: true,
    blending: AdditiveBlending,
    depthWrite: false,
    side: DoubleSide,
    toneMapped: false,
  })
  const pool = new Mesh(new BufferGeometry(), poolMaterial)
  pool.renderOrder = 1
  scene.add(pool)

  // ——— Dust ———

  const dustGeometry = new BufferGeometry()
  const along = new Float32Array(maxDust)
  const offset = new Float32Array(maxDust * 2)
  const seed = new Float32Array(maxDust)
  const kind = new Float32Array(maxDust)
  for (let index = 0; index < maxDust; index++) {
    along[index] = Math.random()
    // Most motes inside the shaft's radius, a quarter scattered around it.
    const inside = Math.random() < 0.78
    const radius = inside ? Math.sqrt(Math.random()) * 1.05 : 1.1 + Math.random() * 1.6
    const angle = Math.random() * Math.PI * 2
    offset[index * 2] = Math.cos(angle) * radius
    offset[index * 2 + 1] = Math.sin(angle) * radius
    seed[index] = Math.random()
    kind[index] = index % fibreEvery === 0 ? 1 : 0
  }
  // Points need a position attribute; the shader computes the real one.
  dustGeometry.setAttribute("position", new Float32BufferAttribute(new Float32Array(maxDust * 3), 3))
  dustGeometry.setAttribute("along", new Float32BufferAttribute(along, 1))
  dustGeometry.setAttribute("offset", new Float32BufferAttribute(offset, 2))
  dustGeometry.setAttribute("seed", new Float32BufferAttribute(seed, 1))
  dustGeometry.setAttribute("kind", new Float32BufferAttribute(kind, 1))
  const dustMaterial = new ShaderMaterial({
    uniforms: {
      time: { value: 0 },
      top: { value: windowCentre.clone() },
      axis: { value: basePatchCentre.clone().sub(windowCentre) },
      basisU: { value: new Vector3(1, 0, 0) },
      basisV: { value: new Vector3(0, 0, 1) },
      radii: { value: new Vector2(0.3, 0.8) },
      scale: { value: 1 },
      size: { value: 1 },
      speed: { value: 1 },
      glint: { value: 1 },
      outside: { value: 0.02 },
      focus: { value: 5 },
      dof: { value: 1 },
      cloud: { value: 1 },
      drift: { value: new Vector3() },
      disturbAt: { value: new Vector3(0, -10, 0) },
      disturbVelocity: { value: new Vector3() },
      pointer: { value: 1 },
      color: { value: new Color(0.78, 0.87, 1) },
    },
    vertexShader: /* glsl */ `
      attribute float along;
      attribute vec2 offset;
      attribute float seed;
      attribute float kind;
      uniform float time;
      uniform vec3 top;
      uniform vec3 axis;
      uniform vec3 basisU;
      uniform vec3 basisV;
      uniform vec2 radii;
      uniform float scale;
      uniform float size;
      uniform float speed;
      uniform float glint;
      uniform float outside;
      uniform float focus;
      uniform float dof;
      uniform float cloud;
      uniform vec3 drift;
      uniform vec3 disturbAt;
      uniform vec3 dist"#;
