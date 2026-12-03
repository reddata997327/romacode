//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/plugin/structure.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum PlacementKind {
    Prepend,
    Append,
    Before,
    After,
    Replace,
}
impl PlacementKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PlacementKind::Prepend => "prepend",
            PlacementKind::Append => "append",
            PlacementKind::Before => "before",
            PlacementKind::After => "after",
            PlacementKind::Replace => "replace",
        }
    }
}
pub type Placement = String /* { readonly kind: PlacementKind */; // original: type Placement = { readonly kind: PlacementKind
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Claim {
    pub key: String,
    pub plugin: String,
    pub placement: Placement,
    pub render: Render,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Slotted {
    pub before: String /* ReadonlyArray<Claim<Render>> */,
    pub prepend: String /* ReadonlyArray<Claim<Render>> */,
    pub append: String /* ReadonlyArray<Claim<Render>> */,
    pub after: String /* ReadonlyArray<Claim<Render>> */,
    pub replace: Option<String /* Claim<Render> */>,
}
pub type Suppressed = String /* {
  readonly claim: Claim<Render>
  // The winning claim for a conflict or boundary suppression */; // original: type Suppressed = {
  readonly claim: Claim<Render>
  // The winning claim for a conflict or boundary suppression
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Degraded {
    pub claim: String /* Claim<Render> */,
    pub to: String,
}
// Original TypeScript signature (returns Slotted<Render>).
pub fn emptySlotted() {
    // return EMPTY
}
pub fn contains(_ancestor: String, _path: String) {
    // return path.startsWith(ancestor + ".")
}
// Original TypeScript signature (returns ).
pub fn resolveSlots(_input______readonly_paths__ReadonlySet_string____readonly_claims__ReadonlyArray_Claim_Render____: String) {
    // readonly slotted: ReadonlyMap<string, Slotted<Render>>
    //   readonly suppressed: ReadonlyArray<Suppressed<Render>>
    //   readonly degraded: ReadonlyArray<Degraded<Render>>
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Pure resolution of the slot tree: the mounted slot paths plus plugin claims
// in, per-path placement buckets plus diagnostics out. No solid, no I/O —
// every policy rule (replacement takeover, hierarchy-beats-timeline,
// last-enabled-wins, missing-target degradation) is testable as a data
// transform.

// Normalized from the public SlotClaim shape by the plugin API: exactly one
// placement kind, the target path erased to a string so the resolver stays
// independent of the slot map.
 readonly target: string }

// One plugin's registered slot claim, in enable order within the claims array.
// Everything one mounted slot renders besides its own children: siblings
// around the boundary, contributions inside it, and at most one takeover.
 absent when a
  // replacement's target no longer exists (missing replacements never degrade).
  readonly by?: Claim<Render>
}

const EMPTY: Slotted<never> = { before: [], prepend: [], append: [], after: [] }



// The tree's one containment rule: a path contains every path it prefixes.
// Shared with the <Slot> mount assertion so the spellings cannot drift.


// `paths` is the set of currently mounted slot paths; `claims` is every
// active claim in plugin enable order. The result maps each targeted path to
// its placement buckets — untargeted paths are absent and render as empty.
 {
  const suppressed: Suppressed<Render>[] = []
  const degraded: Degraded<Render>[] = []

  // Pass 1 — replacement boundaries. Per target the last-enabled claim wins;
  // then an accepted boundary swallows every replacement strictly inside it,
  // regardless of enable order (hierarchy beats timeline).
  const winners = new Map<string, Claim<Render>>()
  for (const claim of input.claims) {
    if (claim.placement.kind !== "replace") continue
    if (!validPath(claim.placement.target) || !input.paths.has(claim.placement.target)) {
      suppressed.push({ claim })
      continue
    }
    const prior = winners.get(claim.placement.target)
    if (prior) suppressed.push({ claim: prior, by: claim })
    winners.set(claim.placement.target, claim)
  }
  const boundaries = new Map<string, Claim<Render>>()
  const containing = (path: string) => {
    for (const [boundary, winner] of boundaries) if (contains(boundary, path)) return winner
    return undefined
  }
  // Shallow boundaries first, so a nested replacement meets its container.
  for (const [path, winner] of [...winners].sort((a, b) => depth(a[0]) - depth(b[0]))) {
    const outer = containing(path)
    if (outer) {
      suppressed.push({ claim: winner, by: outer })
      continue
    }
    boundaries.set(path, winner)
  }

  // Pass 2 — additive claims, in enable order. A claim whose target sits
  // inside a replaced boundary is suppressed; a claim whose target is gone
  // degrades to appending on the nearest surviving ancestor.
  const buckets = new Map<
    string,
    { before: Claim<Render>[]; prepend: Claim<Render>[]; append: Claim<Render>[]; after: Claim<Render>[] }
  >()
  const bucket = (path: string) => {
    const existing = buckets.get(path)
    if (existing) return existing
    const fresh = { before: [], prepend: [], append: [], after: [] }
    buckets.set(path, fresh)
    return fresh
  }
  for (const claim of input.claims) {
    const kind = claim.placement.kind
    if (kind === "replace") continue
    const target = claim.placement.target
    if (!validPath(target)) {
      suppressed.push({ claim })
      continue
    }
    // Inside placements targeting a replaced boundary are part of its
    // contents; sibling placements on the boundary itself stay outside it.
    const inside = kind === "prepend" || kind === "append" ? boundaries.get(target) : undefined
    const outer = inside ?? containing(target)
    if (outer) {
      suppressed.push({ claim, by: outer })
      continue
    }
    if (input.paths.has(target)) {
      bucket(target)[kind].push(claim)
      continue
    }
    const ancestor = survivingAncestor(target, input.paths)
    if (ancestor === undefined) {
      suppressed.push({ claim })
      continue
    }
    // The ancestor is never a replaced boundary (containing() caught that).
    // Appending is load-bearing: a parent slot registers before its children
    // and <Slot> renders append after them, so the transient degradation
    // during a nested mount never instantiates anything.
    degraded.push({ claim, to: ancestor })
    bucket(ancestor).append.push(claim)
  }

  const slotted = new Map<string, Slotted<Render>>()
  for (const [path, lists] of buckets) slotted.set(path, lists)
  for (const [path, winner] of boundaries) slotted.set(path, { ...(buckets.get(path) ?? EMPTY), replace: winner })
  return { slotted, suppressed, degraded }
}

function depth(path: string) {
  return path.split(".").length
}

function validPath(path: string) {
  return path.length > 0 && !path.startsWith(".") && !path.endsWith(".") && !path.includes("..")
}

function survivingAncestor(path: string, paths: ReadonlySet<string>) {
  // lastIndexOf clamps a negative start to 0, so stop before index 0 to avoid
  // looping on a leading dot.
  for (let index = path.lastIndexOf("."); index > 0; index = path.lastIndexOf(".", index - 1)) {
    const ancestor = path.slice(0, index)
    if (paths.has(ancestor)) return ancestor
  }
  return undefined
}"#;
