//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/diff-viewer-image.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useTerminalDimensions } from "@opentui/solid"
//   import type { MouseEvent } from "@opentui/core"
//   import { createResource, createSignal, Match, onCleanup, Show, Switch } from "solid-js"
//   import { DialogImagePreview } from "../../component/dialog-image-preview"
//   import { useTheme } from "../../context/theme"
//   import { useDialog } from "../../ui/dialog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn isDiffImageFile(_file: String) {
    // return /\.(png|jpe?g|webp|gif)$/i.test(file)
}
pub fn DiffViewerImage(_props______file__string___load___file__string__signal__AbortSignal_____Promise_Uint8Array____label___string__: String) {
    // const theme = useTheme()
    //   const dialog = useDialog()
    //   const dimensions = useTerminalDimensions()
    //   const height = () => Math.max(3, Math.min(8, Math.floor(dimensions().height / 4)))
    //   const [image] = createResource(
    //     () => {
    //       const controller = new AbortController()
    //       onCleanup(() => controller.abort())
    //       return { file: props.file, signal: controller.signal }
    //     },
    //     (input) => props.load(input.file, input.signal),
    //   )
    //
    //   return (
    //     <box width="100%" flexShrink={0} gap={1} paddingLeft={1} paddingRight={1} paddingBottom={1}>
    //       <text fg={theme.text.muted}>{props.label ?? "Working tree preview"}</text>
    //       <box height={height() + 2} flexShrink={0} gap={1}>
    //         <Switch>
    //           <Match when={image.error}>
    //             <text fg={theme.text.feedback.error.base}>Could not load image</text>
    //           </Match>
    //           <Match when={image.loading}>
    //             <text fg={theme.text.muted}>Loading image…</text>
    //           </Match>
    //           <Match when={!image.error && image()} keyed>
    //             {(bytes) => {
    //               const [failed, setFailed] = createSignal(false)
    //               const [size, setSize] = createSignal<string>()
    //               const open = (event: MouseEvent) => {
    //                 if (event.button !== 0 || !size() || failed()) return
    //                 event.stopPropagation()
    //                 dialog.replace(() => (
    //                   <DialogImagePreview
    //                     images={[
    //                       {
    //                         uri: `data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`,
    //                         mention: { text: props.file },
    //                       },
    //                     ]}
    //                     initial={0}
    //                   />
    //                 ))
    //               }
    //               return (
    //                 <Show
    //                   when={!failed()}
    //                   fallback={<text fg={theme.text.feedback.error.base}>Could not decode image</text>}
    //                 >
    //                   <box width="100%" height={height()} onMouseUp={open}>
    //                     <image
    //                       id={`diff-image-${props.file}`}
    //                       source={bytes}
    //                       fit="fit"
    //                       protocol="auto"
    //                       width="100%"
    //                       height="100%"
    //                       onLoad={(loaded) => setSize(`${loaded.width} x ${loaded.height}`)}
    //                       onError={() => setFailed(true)}
    //                     />
    //                   </box>
    // // ... (truncated 18 lines)
}
