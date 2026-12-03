//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-pair.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TextAttributes } from "@romatui/core"
//   import { useTerminalDimensions } from "@romatui/solid"
//   import { createMemo, createResource, createSignal, For, Show } from "solid-js"
//   import { renderUnicodeCompact } from "@romacode/util/qr"
//   import { useClient } from "../context/client"
//   import { useTheme } from "../context/theme"
//   import { DialogHeader, DialogLayout, useDialog } from "../ui/dialog"
//   import { Link } from "../ui/link"
//   import { errorMessage } from "../util/error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DialogPair() {
    // const client = useClient()
    //   const dialog = useDialog()
    //   const dimensions = useTerminalDimensions()
    //   const theme = useTheme().surface("dialog")
    //   const [loadError, setLoadError] = createSignal<unknown>()
    //
    //   dialog.setSize("large")
    //   dialog.setCentered(true)
    //
    //   const [info] = createResource(() =>
    //     Promise.all([client.api.server.info(), client.api.server.pair()])
    //       .then(([server, pairing]) => {
    //         const link = (url: string) => new URL(`/auth/connect/${pairing.code}`, url).href
    //         const local = server.urls[0] ? new URL(server.urls[0]) : undefined
    //         if (local) local.hostname = "localhost"
    //         return {
    //           links: server.urls.map(link),
    //           localhost: local ? link(local.href) : undefined,
    //           minutes: Math.round(pairing.expires_in / 60),
    //           loopback: server.urls.some((url) => ["localhost", "127.0.0.1", "[::1]"].includes(new URL(url).hostname)),
    //         }
    //       })
    //       .catch((error) => {
    //         setLoadError(error)
    //         return undefined
    //       }),
    //   )
    //   const horizontal = createMemo(() => dimensions().width >= 96)
    //   const content = () => {
    //     const value = info()
    //     if (!value) return
    //     return (
    //       <box flexDirection={horizontal() ? "row" : "column"} alignItems={horizontal() ? "flex-start" : "center"} gap={2}>
    //         <box width={horizontal() ? 29 : "100%"} flexShrink={0} gap={1}>
    //           <text fg={theme.text.muted} wrapMode="word">
    //             Open a link to connect. Links work once and expire in {value.minutes} minutes.
    //           </text>
    //           <Show when={value.localhost}>
    //             {(url) => (
    //               <box>
    //                 <text fg={theme.text.muted}>This device</text>
    //                 <Link href={url()} fg={theme.text.base}>
    //                   {url()}
    //                 </Link>
    //               </box>
    //             )}
    //           </Show>
    //           <box>
    //             <text fg={theme.text.muted}>Links</text>
    //             <For each={value.links}>
    //               {(url) => (
    //                 <Link href={url} fg={theme.text.base}>
    //                   {url}
    //                 </Link>
    //               )}
    //             </For>
    //           </box>
    //           <Show when={value.loopback}>
    //             <text fg={theme.text.muted} wrapMode="word">
    //               Run `romacode service set hostname 0.0.0.0` to access the service remotely.
    // // ... (truncated 51 lines)
}
