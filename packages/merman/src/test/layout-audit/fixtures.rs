//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/test/layout-audit/fixtures.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FlowchartDirection } from "../../flowchart/types.js"
//   import type { StateDiagramDirection } from "../../state/types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutFixture {
    pub id: String,
    pub kind: String /* "flowchart" | "state" */,
    pub family: String,
    pub profile: LabelProfile,
    pub source: String,
    pub curated: Option<bool>,
}
pub const deploymentArchitectureSource: &str = "flowchart LR\n    Client[Romacode client]\n\n    subgraph CF[Cloudflare]\n      DNS[github.com/reddata997327/romacode]\n      Web[Console frontend Worker]\n      Proxy[Console API proxy Worker]\n      Infer[inference-next Worker]\n      KV[Model registry KV]\n      Redis[Upstash Redis]\n      Logs[Axiom / Cloudflare logs]\n      Lake[Pipeline to R2 data lake]\n    end\n\n    subgraph AWS[AWS]\n      EKS[EKS cluster]\n      API[Console API pod<br/>1 replica]\n      OTEL[OTel collector]\n      ECR[ECR]\n    end\n\n    DB[(PlanetScale)]\n    Models[Anthropic / OpenAI / other providers]\n\n    Client -->|/inference/*| DNS --> Infer\n    Client -->|/console/*| DNS --> Web\n    Web -->|/console/api, /auth, etc.| Proxy\n    Proxy -->|Cloudflare VPC service| API\n\n    Infer -->|public DATABASE_URL| DB\n    Infer --> KV\n    Infer --> Redis\n    Infer --> Models\n    Infer --> Logs\n    Infer --> Lake\n\n    API -->|private DATABASE_AWS_URL| DB\n    API --> OTEL\n    ECR --> API";
// Original TypeScript signature (returns readonly LayoutFixture[]).
pub fn layoutFixtures() {
    // const flowcharts = Object.entries(flowFamilies).flatMap(([family, source]) =>
    //     flowVariants.map(([direction, profile]) => ({
    //       id: `flowchart/${family}/${direction.toLowerCase()}-${profile}`,
    //       kind: "flowchart" as const,
    //       family,
    //       profile,
    //       source: source(direction, profile),
    //     })),
    //   )
    //   const states = Object.entries(stateFamilies).flatMap(([family, source]) =>
    //     stateVariants.map(([direction, profile]) => ({
    //       id: `state/${family}/${direction.toLowerCase()}-${profile}`,
    //       kind: "state" as const,
    //       family,
    //       profile,
    //       source: source(direction, profile),
    //     })),
    //   )
    //   return [
    //     ...flowcharts,
    //     {
    //       id: "flowchart/deployment-architecture/curated",
    //       kind: "flowchart" as const,
    //       family: "deployment-architecture",
    //       profile: "short" as const,
    //       source: deploymentArchitectureSource,
    //       curated: true,
    //     },
    //     {
    //       id: "flowchart/grouped-fanout/curated",
    //       kind: "flowchart" as const,
    //       family: "grouped-fanout",
    //       profile: "short" as const,
    //       source: `flowchart TD
    //   subgraph Group
    //     S[Source]
    //     S -->|route 0 detail| N0[Node 0]
    //     S -->|route 1 detail| N1[Node 1]
    //     S -->|route 2 detail| N2[Node 2]
    //     S -->|route 3 detail| N3[Node 3]
    //   end`,
    //       curated: true,
    //     },
    //     {
    //       id: "flowchart/subgraph-pipeline/curated",
    //       kind: "flowchart" as const,
    //       family: "subgraph-pipeline",
    //       profile: "short" as const,
    //       source: `flowchart TD
    //   subgraph S1["1. provider.transform (seed)"]
    //     A1["Catalog model → copy catalog variants"]
    //     A2["Custom model → apply package/modelID/limit + seed default variants"]
    //   end
    //   subgraph S2["2. plugin model.transform"]
    //     B["Plugin can replace variants, clear to [], or ignore"]
    //   end
    //   subgraph S3["3. config model.transform (post)"]
    //     C1{"Config sets reasoning or variants?"}
    //     C1 -- yes --> C2["Apply explicit config"]
    //     C1 -- no --> C3{"Config changed package (or recreated removed model)?"}
    // // ... (truncated 8 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type LabelProfile = "short" | "long" | "unicode"

const flowVariants = [
  ["TB", "short"],
  ["TD", "long"],
  ["BT", "unicode"],
  ["LR", "short"],
  ["RL", "long"],
  ["TB", "unicode"],
  ["TD", "short"],
  ["BT", "long"],
  ["LR", "unicode"],
  ["RL", "short"],
  ["LR", "long"],
  ["TD", "unicode"],
  ["TB", "long"],
  ["BT", "short"],
  ["RL", "unicode"],
] as const satisfies readonly (readonly [FlowchartDirection, LabelProfile])[]

const stateVariants = [
  ["TB", "short"],
  ["TD", "long"],
  ["LR", "unicode"],
  ["RL", "short"],
  ["TB", "long"],
  ["TD", "unicode"],
  ["LR", "short"],
  ["RL", "long"],
  ["LR", "long"],
  ["TD", "short"],
  ["TB", "unicode"],
  ["RL", "unicode"],
  ["BT", "short"],
  ["BT", "long"],
  ["BT", "unicode"],
] as const satisfies readonly (readonly [StateDiagramDirection, LabelProfile])[]

function nodeLabel(id: string, profile: LabelProfile): string {
  if (profile === "long") return `${id} deliberate deployment stage with a long descriptive label`
  if (profile === "unicode") return `${id} 東京<br/>résumé 🚀`
  return `${id} node`
}

function edgeLabel(id: string, profile: LabelProfile): string {
  if (profile === "long") return `${id} transition carrying detailed deployment context`
  if (profile === "unicode") return `${id} 東京<br/>✓ prêt`
  return `${id} edge`
}

function flowNode(id: string, profile: LabelProfile): string {
  return `  ${id}["${nodeLabel(id, profile)}"]`
}

function flowEdge(from: string, to: string, id: string, profile: LabelProfile): string {
  return `  ${from} -->|"${edgeLabel(id, profile)}"| ${to}`
}

function flowSource(
  direction: FlowchartDirection,
  profile: LabelProfile,
  nodes: readonly string[],
  edges: readonly [from: string, to: string, id: string][],
  extra: readonly string[] = [],
): string {
  return [
    `flowchart ${direction}`,
    ...nodes.map((id) => flowNode(id, profile)),
    ...extra,
    ...edges.map(([from, to, id]) => flowEdge(from, to, id, profile)),
  ].join("\n")
}

const flowFamilies = {
  chain(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C", "D", "E", "F"],
      [
        ["A", "B", "E01"],
        ["B", "C", "E02"],
        ["C", "D", "E03"],
        ["D", "E", "E04"],
        ["E", "F", "E05"],
      ],
    )
  },
  fork(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C", "D", "E"],
      [
        ["A", "B", "E01"],
        ["A", "C", "E02"],
        ["A", "D", "E03"],
        ["A", "E", "E04"],
      ],
    )
  },
  join(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C", "D", "E"],
      [
        ["A", "E", "E01"],
        ["B", "E", "E02"],
        ["C", "E", "E03"],
        ["D", "E", "E04"],
      ],
    )
  },
  cycle(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C", "D"],
      [
        ["A", "B", "E01"],
        ["B", "C", "E02"],
        ["C", "D", "E03"],
        ["D", "A", "E04"],
        ["C", "A", "E05"],
      ],
    )
  },
  crossing(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C", "D", "E", "F"],
      [
        ["A", "C", "E01"],
        ["A", "D", "E02"],
        ["B", "C", "E03"],
        ["B", "D", "E04"],
        ["C", "E", "E05"],
        ["D", "F", "E06"],
      ],
    )
  },
  "decision-loops"(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C", "D", "E", "F", "G", "H", "I"],
      [
        ["A", "B", "E01"],
        ["A", "C", "E02"],
        ["B", "D", "E03"],
        ["D", "E", "E04"],
        ["E", "B", "E05"],
        ["C", "F", "E06"],
        ["F", "G", "E07"],
        ["G", "C", "E08"],
        ["E", "H", "E09"],
        ["G", "H", "E10"],
        ["H", "A", "E11"],
        ["D", "I", "E12"],
        ["F", "I", "E13"],
      ],
    )
  },
  parallel(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C"],
      [
        ["A", "B", "E01"],
        ["A", "B", "E02"],
        ["A", "B", "E03"],
        ["B", "C", "E04"],
        ["B", "C", "E05"],
      ],
    )
  },
  self(direction: FlowchartDirection, profile: LabelProfile) {
    return flowSource(
      direction,
      profile,
      ["A", "B", "C"],
      [
        ["A", "A", "E01"],
        ["A", "B", "E02"],
        ["B", "B", "E03"],
        ["B", "C", "E04"],
      ],
    )
  },
  subgraph(direction: FlowchartDirection, profile: LabelProfile) {
    return [
      `flowchart ${direction}`,
      `  subgraph Left["Left ${nodeLabel("SG1", profile)}"]`,
      flowNode("A", profile),
      flowNode("B", profile),
      "  end",
      `  subgraph Right["Right ${nodeLabel("SG2", profile)}"]`,
      flowNode("C", profile),
      flowNode("D", profile),
      "  end",
      flowEdge("A", "B", "E01", profile),
      flowEdge("A", "C", "E02", profile),
      flowEdge("B", "D", "E03", profile),
      flowEdge("C", "D", "E04", profile),
    ].join("\n")
  },
  "nested-subgraph"(direction: FlowchartDirection, profile: LabelProfile) {
    const local = direction === "LR" || direction === "RL" ? "TB" : "LR"
    return [
      `flowchart ${direction}`,
      `  subgraph Outer["Outer ${nodeLabel("SG1", profile)}"]`,
      `    direction ${local}`,
      `    subgraph Inner["Inner ${nodeLabel("SG2", profile)}"]`,
      flowNode("A", profile),
      flowNode("B", profile),
      "    end",
      flowNode("C", profile),
      "  end",
      flowNode("D", profile),
      flowEdge("A", "B", "E01", profile),
      flowEdge("A", "C", "E02", profile),
      flowEdge("B", "D", "E03", profile),
      flowEdge("C", "D", "E04", profile),
    ].join("\n")
  },
} satis"#;
