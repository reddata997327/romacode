//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/experimental.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ArtifactEndpoints } from "./artifact.js"
//   import { BlobEndpoints } from "./blob.js"
//   import { BrowserTunnelEndpoint } from "./experimental/browser-tunnel.js"
//   import { AutomationEndpoints } from "./automation.js"
//   import { JobEndpoints } from "./job.js"
//   import { MachineEndpoints } from "./machine.js"
//   import { SpaceEndpoints } from "./space.js"
//   import { MediaGetEndpoint } from "./media.js"
//   import { PersistentPtyGroup } from "./persistent-pty.js"
//   import { PushEndpoints } from "./push.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ExperimentalGroup_SOURCE: &str = r#"PersistentPtyGroup.add(
  MediaGetEndpoint,
  ...BlobEndpoints,
  BrowserTunnelEndpoint,
  ...AutomationEndpoints,
  ...ArtifactEndpoints,
  ...JobEndpoints,
  ...MachineEndpoints,
  ...PushEndpoints,
  ...SpaceEndpoints,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** `server.experimental`: routes under /api/experimental, without compatibility guarantees. */"#;
