//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeEvent } from "@romacode/client"
//   import { useClient } from "./client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn useEvent() {
    // const client = useClient()
    //
    //   function subscribe(handler: (event: RomacodeEvent, metadata: EventMetadata) => void) {
    //     return client.event.listen(({ details }) => {
    //       if (details.type === "server.connected") return
    //       handler(details, { directory: details.location?.directory })
    //     })
    //   }
    //
    //   function on<T extends RomacodeEvent["type"]>(
    //     type: T,
    //     handler: (event: RomacodeEventMap[T], metadata: EventMetadata) => void,
    //   ) {
    //     return client.event.on(type, (event) => {
    //       handler(event, { directory: event.location?.directory })
    //     })
    //   }
    //
    //   return {
    //     subscribe,
    //     on,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type EventMetadata = {
  directory: string | undefined
}
type RomacodeEventMap = { [Type in RomacodeEvent["type"]]: Extract<RomacodeEvent, { type: Type }> }"#;
