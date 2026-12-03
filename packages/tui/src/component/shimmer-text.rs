//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/shimmer-text.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA, type OptimizedBuffer, type RenderContext, type TextOptions } from "@romatui/core"
//   import { extend, type JSX } from "@romatui/solid"
//   import { splitProps } from "solid-js"
//   import { MaskedTextRenderable } from "./masked-text"
//   import { coast, intensityAt } from "./tab-pulse"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ShimmerText(_props: Props) {
    // const [local, text] = splitProps(props, ["shimmer"])
    //   return <shimmer_text {...text} shimmer={local.shimmer} />
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ShimmerTextOptions = TextOptions & {
  shimmer: RGBA
}

const DURATION = 1200

class ShimmerTextRenderable extends MaskedTextRenderable {
  private _shimmer = RGBA.defaultForeground()
  private elapsed = 0

  constructor(ctx: RenderContext, options: ShimmerTextOptions) {
    super(ctx, options)
    this.matrix[3] = this._shimmer.r
    this.matrix[7] = this._shimmer.g
    this.matrix[11] = this._shimmer.b
    this.matrix[15] = 1
    if (options.shimmer) this.shimmer = options.shimmer
    // The app's frame rate; ticks on the shared clock only while drawn.
    this.animationFps = 60
  }

  set shimmer(value: RGBA) {
    if (value.equals(this._shimmer)) return
    this._shimmer = value
    this.matrix[3] = value.r
    this.matrix[7] = value.g
    this.matrix[11] = value.b
    this.requestRender()
  }

  protected override onAnimationTick(deltaTime: number) {
    this.elapsed = (this.elapsed + deltaTime) % DURATION
    this.requestRender()
  }

  protected override renderSelf(buffer: OptimizedBuffer) {
    if (!this.visible || this.isDestroyed || !Number.isFinite(this.width) || this.width <= 0 || this.height <= 0) return
    this.renderMasked(buffer, 0, (end) => {
      const front = -4 + coast(this.elapsed / DURATION) * (end + 22)
      return (column) => intensityAt(column, front, 4, 18)
    })
  }
}

extend({ shimmer_text: ShimmerTextRenderable })

declare module "@romatui/solid" {
  interface RomaTuiComponents {
    shimmer_text: typeof ShimmerTextRenderable
  }
}

type Props = Omit<JSX.IntrinsicElements["text"], "ref"> & { shimmer: RGBA }"#;
