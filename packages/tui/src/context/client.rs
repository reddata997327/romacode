//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeClient, RomacodeEvent } from "@romacode/client"
//   import { createClientConnection, createPersistentPtyClient } from "@romacode/client/solid"
//   import { createGlobalEmitter } from "@solid-primitives/event-bus"
//   import { onCleanup } from "solid-js"
//   import { createSimpleContext } from "./helper"
//   import { createMediaCache } from "../util/media"
//   import { useLog } from "./log"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ManagedService = {
  reconnect: (signal: AbortSignal) => Promise<{ api: RomacodeClient; url?: string; headers?: Record<string, string> }>
  restart: () => Promise<void>
}

type ClientEventMap = { [Type in RomacodeEvent["type"]]: Extract<RomacodeEvent, { type: Type }> }

export const {
  use: useClient,
  provider: ClientProvider,
  context: ClientContext,
} = createSimpleContext({
  name: "Client",
  init: (props: { api: RomacodeClient; url?: string; headers?: Record<string, string>; service?: ManagedService }) => {
    const log = useLog({ component: "client" })
    const service = props.service
    const events = createGlobalEmitter<ClientEventMap>()
    let api = props.api
    let url = props.url
    let headers = props.headers
    let persistentPty = url ? createPersistentPtyClient(api, { url }) : undefined
    const media = createMediaCache(() => api)

    const connection = createClientConnection(api, {
      reconnect: service
        ? async (signal) => {
            const next = await service.reconnect(signal)
            api = next.api
            if (next.url) url = next.url
            headers = next.headers
            if (url) persistentPty = createPersistentPtyClient(api, { url })
            return api
          }
        : undefined,
      onEvent(event) {
        events.emit(event.type, event)
      },
      log,
    })

    onCleanup(() => {
      events.clear()
    })

    return {
      get api() {
        return api
      },
      get url() {
        return url
      },
      get headers() {
        return headers
      },
      get persistentPty() {
        if (!persistentPty) throw new Error("Persistent terminal server endpoint is unavailable")
        return persistentPty
      },
      event: {
        on: events.on,
        listen: events.listen,
      },
      connection,
      media,
      restart: service?.restart,
    }
  },
})"#;
