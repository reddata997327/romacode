//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/script/romacode-plugin.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Romacode plugin contract 2.0: the types of a script plugin, as the module `romacode:plugin`.
// Generated from crates/plugin-abi/schema/v2.json by `bun run generate` (script/gen/plugin-types-ts.ts). Do not edit.
//
// The host registers the real module; this file only types it for `tsc` and editors. Place it beside your plugin
// (or run `romacode-native plugin types <dir>`) and check with `romacode-native plugin check <dir>`.
//
// Handlers that act may be `async`: `await host.confirm({ ... })` and `await host.fetch({ ... })` wait in a
// straight line, and the plugin goes on with other calls meanwhile. A failed wait rejects with an `Error` named
// `HostError`, or `AbortError` when its mount closed first. A task keeps the owner of the handler that started it:
// what it asks for after a wait is still that mount's, or the activation's. `sleep` and `every` keep time on the
// host's clock, with no thread.

declare module "romacode:plugin" {
  // The contract's definitions --------------------------------------------------------------------------------------

  /** Where an absolute node sits: cells from its parent's edges, and its paint order. */
  export type Absolute = {
    top?: number | null
    right?: number | null
    bottom?: number | null
    left?: number | null
    z?: number
  }

  /** What a click asks the host to do. */
  export type Action = {
    name: string
    input?: string | null
    type: "command"
  }

  /** A notice. */
  export type Alert = {
    title: string
    message: string
    action?: Action | null
    size?: PanelSize | null
    centered?: boolean
  }

  export type Align = "stretch" | "start" | "center" | "end"

  /** One of a named group of a scroll's anchors. */
  export type Anchor = {
    group: string
    variant?: string
  }

  /** An anchor and its row in its scroll's content. */
  export type AnchorAt = {
    id: string
    owner: string
    row: number
    index?: number
    variant?: string
  }

  /** A notification and a sound. */
  export type Attention = {
    message: string
    title?: string | null
    notify?: When | null
    sound?: Sound | null
  }

  /** One key of a layer. */
  export type Bind = {
    key: string
    name: string
    title?: string | null
    hold?: boolean
    command?: string | null
  }

  /** A border on a box's edge. */
  export type Border = {
    sides?: Sides
    style?: BorderStyle
    color?: Color | null
    title?: string | null
    title_align?: TitleAlign
    bottom_title?: string | null
    bottom_title_align?: TitleAlign
  }

  export type BorderStyle = "single" | "double" | "rounded" | "heavy"

  export type Button = "left" | "middle" | "right"

  /** What changed since a render's or a surface's last view. */
  export type Changed = {
    all?: boolean
    sessions?: string[]
    lists?: string[]
    messages?: Array<[string, string]>
    locations?: LocationRef[]
    local?: boolean
    size?: boolean
    woken?: boolean
  }

  /** What a click on a node runs. */
  export type Click = {
    action: Action
    on: Press
  }

  /** A theme token path (`text.muted`), a scale step (`interactive.500`), `#rrggbb`, or an Rgba. */
  export type Color = Rgba | string

  /** The composer on screen. */
  export type Composer = {
    text: string
    cursor: number
    focused: boolean
  }

  /** An edit of the composer. */
  export type ComposerEdit = {
    text: string
    type: "set"
  } | {
    text: string
    type: "insert"
  } | {
    type: "submit"
  }

  /** A question with two answers. */
  export type Confirm = {
    title: string
    message: string
    action: Action
    label?: ConfirmLabel
    size?: PanelSize | null
    centered?: boolean
  }

  /** The labels of a confirm's answers. */
  export type ConfirmLabel = {
    confirm?: string | null
    cancel?: string | null
  }

  /** Content a view gave the host (`View::content`). */
  export type ContentRef = number

  /** A dialog the host shows. */
  export type Dialog = {
    title: string
    action: Action
    placeholder?: string | null
    value?: string | null
    description?: string | null
    type: "prompt"
  } | {
    key: string
    type: "close"
  } | {
    dialog: Dialog
    dismissed: Action
    type: "dismissable"
  } | Panel & {
    type: "panel"
  } | Select & {
    type: "select"
  } | Confirm & {
    type: "confirm"
  } | Alert & {
    type: "alert"
  } | ErrorDetails & {
    type: "error-details"
  } | Images & {
    type: "images"
  } | DialogSurface & {
    type: "surface"
  }

  /** A dialog whose body is a new mount of the plugin's dialog surface. */
  export type DialogSurface = {
    surface: string
    key?: string | null
    size?: PanelSize | null
    centered?: boolean
    title?: string | null
  }

  export type DiffView = "unified" | "split"

  /** Where a dropped drag started. */
  export type Dragged = {
    surface: string
    node: string
  }

  export type Edge = "top" | "bottom"

  /** Cells at each edge. */
  export type Edges = {
    top?: number
    right?: number
    bottom?: number
    left?: number
  }

  /** The host's view of an error. */
  export type ErrorDetails = {
    title: string
    error: string
    source?: string | null
    context?: string | null
    back?: Action | null
    reference?: string | null
    key?: string | null
    plugin?: string | null
  }

  /** A session's family: its subagent sessions. */
  export type Family = {
    members: Member[]
    cost: number
    shells?: number
    scripts?: number
  }

  /** A Markdown code fence. */
  export type Fence = {
    language: string
    info: string
    code: string
    streaming: boolean
    closed: boolean
    key: number
    width?: number
  }

  /** What a `render-fence` request answers. */
  export type Fenced = {
    type: "code"
  } | {
    type: "keep"
  } | {
    lines: Line[]
    fg?: Color | null
    drag?: boolean
    type: "lines"
  }

  /** A request of the HTTP API, which a `reply` request answers. */
  export "#;
