//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/frontend/actions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ImageRenderable, type CliRenderer, type Renderable } from "@romatui/core"
//   import {
//   import { Effect, Schema } from "effect"
//   import { Base64 } from "effect/encoding"
//   import { SimulationProtocol, Terminal } from "../protocol"
//   import { SimulationRenderer } from "./renderer"
//   import { SimulationSemantics } from "./semantics"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Action = String /* SimulationProtocol.Frontend.Action */; // original: type Action = SimulationProtocol.Frontend.Action
pub type Element = String /* SimulationProtocol.Frontend.Element */; // original: type Element = SimulationProtocol.Frontend.Element
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Harness {
    pub renderer: CliRenderer,
    pub mockInput: MockInput,
    pub mockMouse: MockMouse,
    pub resize: String /* (cols: number, rows: number) => void */,
    pub renderOnce: String /* () => Promise<void> */,
    pub screen: String /* () => string */,
}
// Original TypeScript signature (returns Harness).
pub fn createHarness(_renderer: CliRenderer) {
    // const setup = SimulationRenderer.setupFor(renderer)
    //   return {
    //     renderer,
    //     mockInput: setup?.mockInput ?? createMockKeys(renderer),
    //     mockMouse: setup?.mockMouse ?? createMockMouse(renderer),
    //     resize: setup?.resize ?? ((cols, rows) => renderer.resize(cols, rows)),
    //     renderOnce:
    //       setup?.renderOnce ??
    //       (async () => {
    //         renderer.requestRender()
    //         await renderer.idle()
    //       }),
    //     // captureCharFrame follows the test renderer's output sink. Recording
    //     // redirects that sink to the timeline, so read the live render buffer
    //     // instead
}
// Original TypeScript signature (returns Element[]).
pub fn elements(_renderer: CliRenderer) {
    // return all(renderer.root)
    //     .filter((renderable) => renderable.visible && !renderable.isDestroyed)
    //     .map((renderable) => {
    //       const clickable = mouseListeners(renderable) && hit(renderer, renderable)
    //       return {
    //         id: renderable.id,
    //         num: renderable.num,
    //         x: renderable.screenX,
    //         y: renderable.screenY,
    //         width: renderable.width,
    //         height: renderable.height,
    //         focusable: renderable.focusable,
    //         focused: renderable.focused,
    //         clickable,
    //         editor: renderer.currentFocusedEditor === renderable,
    //       } satisfies Element
    //     })
    //     .filter((element) => element.focusable || element.clickable || element.editor)
}
pub fn state(_harness: Harness) {
    // const renderable = harness.renderer.currentFocusedRenderable?.num
    //   return {
    //     focused: {
    //       ...(renderable === undefined ? {} : { renderable }),
    //       editor: Boolean(harness.renderer.currentFocusedEditor),
    //     },
    //     elements: elements(harness.renderer),
    //   }
}
// Original TypeScript signature (returns SimulationProtocol.Frontend.SemanticSnapshot).
pub fn snapshot(_harness: Harness) {
    // const ids = new Set<string>()
    //   const visit = (renderable: Renderable, parent?: string): SimulationProtocol.Frontend.SemanticNode[] => {
    //     if (!renderable.visible || renderable.isDestroyed) return []
    //     const definition = SimulationSemantics.read(renderable)?.()
    //     if (definition && ids.has(renderable.id)) throw new Error(`duplicate semantic UI id: ${renderable.id}`)
    //     if (definition) ids.add(renderable.id)
    //     const node = definition
    //       ? [{ id: renderable.id, ...definition, ...(parent === undefined ? {} : { parent }), element: renderable.num }]
    //       : []
    //     const ancestor = definition ? renderable.id : parent
    //     return [...node, ...children(renderable).flatMap((child) => visit(child, ancestor))]
    //   }
    //   return Schema.decodeUnknownSync(SimulationProtocol.Frontend.SemanticSnapshot)({
    //     format: "romacode-ui-snapshot-v1",
    //     nodes: visit(harness.renderer.root),
    //   })
}
pub fn matches(_harness: String /* Pick<Harness */, __screen__: String, _text: String) {
    // return harness.screen().includes(text)
}
pub const capture_SOURCE: &str = r#"Effect.fn("SimulationActions.capture")(function* (harness: Harness) {
  yield* Effect.tryPromise(() => harness.renderOnce())
  const buffer = harness.renderer.currentRenderBuffer
  return {
    cols: buffer.width,
    rows: buffer.height,
    cursor: [0, 0] as const,
    lines: buffer.getSpanLines().map((line) => ({
      spans: line.spans.map((span) => ({
        text: span.text,
        fg: span.fg.toInts(),
        bg: span.bg.toInts(),
        attributes: span.attributes,
        width: span.width,
      })),
    })),
    images: captureImages(harness.renderer),
  } satisfies Terminal.CapturedFrame
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const execute_SOURCE: &str = r#"Effect.fn("SimulationActions.execute")(function* (harness: Harness, action: Action) {
  switch (action.type) {
    case "ui.type":
      yield* Effect.tryPromise(() => harness.mockInput.typeText(action.text))
      break
    case "ui.press":
      harness.mockInput.pressKey(keyInput(action.key), action.modifiers)
      break
    case "ui.enter":
      harness.mockInput.pressEnter()
      break
    case "ui.arrow":
      harness.mockInput.pressArrow(action.direction)
      break
    case "ui.focus":
      all(harness.renderer.root)
        .find((item) => item.num === action.target)
        ?.focus()
      break
    case "ui.mouse": {
      const params = action.params
      if (params.x >= harness.renderer.width || params.y >= harness.renderer.height)
        return yield* Effect.fail(new Error("mouse position must be within the terminal viewport"))
      const options = { modifiers: params.modifiers }
      SimulationRenderer.recordPointer(harness.renderer, params.action, params.x, params.y)
      switch (params.action) {
        case "move":
          yield* Effect.tryPromise(() => harness.mockMouse.moveTo(params.x, params.y, options))
          break
        case "down":
          yield* Effect.tryPromise(() =>
            harness.mockMouse.pressDown(params.x, params.y, mouseButton(params.button), options),
          )
          break
        case "up":
          yield* Effect.tryPromise(() =>
            harness.mockMouse.release(params.x, params.y, mouseButton(params.but ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type RenderBuffer = {
  readonly width: number
  readonly height: number
  getRealCharBytes(includeAnsi?: boolean): Uint8Array
}

const decoder = new TextDecoder()

function isKeyCode(key: string): key is keyof typeof KeyCodes {
  return Object.hasOwn(KeyCodes, key)
}

function keyInput(key: string): KeyInput {
  const named = key.toUpperCase()
  return isKeyCode(named) ? named : key
}

function children(renderable: Renderable) {
  return renderable.getChildren().filter((child): child is Renderable => "num" in child)
}

function all(renderable: Renderable): Renderable[] {
  return [renderable, ...children(renderable).flatMap(all)]
}

function mouseListeners(renderable: Renderable) {
  // oxlint-disable-next-line no-restricted-globals -- RomaTui does not expose listener state through its public API.
  const general = Reflect.get(renderable, "_mouseListener")
  // oxlint-disable-next-line no-restricted-globals -- RomaTui does not expose listener state through its public API.
  const specific = Reflect.get(renderable, "_mouseListeners")
  return Boolean(general) || (specific && typeof specific === "object" && Object.keys(specific).length > 0)
}

function hit(renderer: CliRenderer, renderable: Renderable) {
  if (renderable.width <= 0 || renderable.height <= 0) return false
  const x = Math.floor(renderable.screenX + renderable.width / 2)
  const y = Math.floor(renderable.screenY + renderable.height / 2)
  const target = renderer.hitTest(x, y)
  return all(renderable).some((item) => item.num === target)
}

/**
 * Builds the harness the simulation server drives.
 *
 * When the renderer is the headless simulation renderer, its TestRendererSetup
 * provides the supported testing APIs. For the visible terminal renderer the
 * harness falls back to `requestRender` + `idle` and reading the private
 * `currentRenderBuffer`.
 */
 it is also the source used by screenshots.
    // oxlint-disable-next-line no-restricted-globals -- RomaTui does not expose the live render buffer publicly.
    screen: () => decoder.decode((Reflect.get(renderer, "currentRenderBuffer") as RenderBuffer).getRealCharBytes()),
  }
}









function captureImages(renderer: CliRenderer): Terminal.CapturedImage[] {
  return all(renderer.root).flatMap((renderable) => {
    if (!(renderable instanceof ImageRenderable) || !renderable.visible || renderable.isDestroyed || !renderable.image)
      return []
    const fitted = renderable.fit === "cover"
      ? { width: renderable.width, height: renderable.height }
      : renderable.getFittedSize(renderable.width, renderable.height)
    if (fitted.width <= 0 || fitted.height <= 0) return []
    const x = renderable.screenX + Math.floor((renderable.width - fitted.width) / 2)
    const y = renderable.screenY + Math.floor((renderable.height - fitted.height) / 2)
    let source = renderable.image
    let extracted: typeof source | undefined
    if (renderable.fit === "cover") {
      const targetAspect = renderable.width / (renderable.height * renderable.cellAspectRatio)
      const sourceAspect = source.width / source.height
      const width = sourceAspect > targetAspect ? Math.max(1, Math.round(source.height * targetAspect)) : source.width
      const height = sourceAspect > targetAspect ? source.height : Math.max(1, Math.round(source.width / targetAspect))
      extracted = source.extract({
        left: Math.floor((source.width - width) / 2),
        top: Math.floor((source.height - height) / 2),
        width,
        height,
      })
      source = extracted
    }
    try {
      const raw = source.raw("rgba8")
      const rgba = new Uint8Array(raw.width * raw.height * 4)
      for (let row = 0; row < raw.height; row++)
        rgba.set(raw.data.subarray(row * raw.stride, row * raw.stride + raw.width * 4), row * raw.width * 4)
      return [{
        x,
        y,
        width: fitted.width,
        height: fitted.height,
        pixelWidth: raw.width,
        pixelHeight: raw.height,
        rgba: Base64.encode(rgba),
      }]
    } finally {
      extracted?.dispose()
    }
  })
}

function mouseButton(button: "left" | "middle" | "right" = "left") {
  return ({ left: 0, middle: 1, right: 2 } as const)[button]
}"#;
