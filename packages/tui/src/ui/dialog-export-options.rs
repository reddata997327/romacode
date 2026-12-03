//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/dialog-export-options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Keymap } from "../context/keymap"
//   import { useNewDesigns } from "../config"
//   import { useTheme } from "../context/theme"
//   import { DialogHeader, DialogLayout, type DialogContext } from "./dialog"
//   import { DialogSelect, DialogSelectChoice } from "./dialog-select"
//   import { createStore } from "solid-js/store"
//   import { createMemo, createSignal, For, Show } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum ExportFormat {
    Markdown,
    Json,
}
impl ExportFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExportFormat::Markdown => "markdown",
            ExportFormat::Json => "json",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ExportLocation {
    Project,
    Temp,
}
impl ExportLocation {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExportLocation::Project => "project",
            ExportLocation::Temp => "temp",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogExportOptionsProps {
    pub defaultThinking: bool,
    pub onConfirm: Option<String /* (options: { */>,
    pub action: String /* "copy" | "export" */,
    pub format: ExportFormat,
    pub location: Option<ExportLocation>,
    pub thinking: bool,
    pub tools: bool,
    pub sanitize: bool,
    pub onCancel: Option<String /* () => void */>,
}
pub fn DialogExportOptions(_props: DialogExportOptionsProps) {
    // const newDesigns = useNewDesigns()
    //   return (
    //     <Show when={newDesigns()} fallback={<LegacyDialogExportOptions {...props} />}>
    //       <DialogExportOptionsList {...props} />
    //     </Show>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Active = ExportFormat | "thinking" | "tools" | "sanitize" | "copy" | "export"



type Row = "format" | "location" | "thinking" | "tools" | "sanitize"

/** Export options as a list of values, under the "new-designs" experiment: ↑/↓ moves, ←/→ or space changes. */
function DialogExportOptionsList(props: DialogExportOptionsProps) {
  const [store, setStore] = createStore({
    format: "markdown" as ExportFormat,
    location: "project" as ExportLocation,
    thinking: props.defaultThinking,
    tools: true,
    sanitize: false,
  })
  const [selected, setSelected] = createSignal<Row>("format")

  const confirm = (action: "copy" | "export") =>
    props.onConfirm?.({
      action,
      format: store.format,
      location: store.location,
      thinking: store.thinking,
      tools: store.tools,
      sanitize: store.sanitize,
    })

  const change = (row: Row) => {
    if (row === "format") return setStore("format", store.format === "markdown" ? "json" : "markdown")
    if (row === "location") return setStore("location", store.location === "project" ? "temp" : "project")
    setStore(row, !store[row])
  }

  const include = (value: boolean) => (value ? "include" : "exclude")
  const options = createMemo(() => [
    {
      title: "Format",
      value: "format" as Row,
      onSelect: () => change("format"),
      footerOverhang: 2,
      footer: <DialogSelectChoice value={store.format} active={selected() === "format"} />,
    },
    {
      title: "Location",
      value: "location" as Row,
      onSelect: () => change("location"),
      footerOverhang: 2,
      footer: <DialogSelectChoice value={store.location} active={selected() === "location"} />,
    },
    ...(store.format === "markdown"
      ? [
          {
            title: "Thinking",
            value: "thinking" as Row,
            onSelect: () => change("thinking"),
            category: "Options",
            footerOverhang: 2,
            footer: <DialogSelectChoice value={include(store.thinking)} active={selected() === "thinking"} />,
          },
          {
            title: "Tools",
            value: "tools" as Row,
            onSelect: () => change("tools"),
            category: "Options",
            footerOverhang: 2,
            footer: <DialogSelectChoice value={include(store.tools)} active={selected() === "tools"} />,
          },
        ]
      : [
          {
            title: "Sanitize",
            value: "sanitize" as Row,
            onSelect: () => change("sanitize"),
            category: "Options",
            footerOverhang: 2,
            footer: <DialogSelectChoice value={store.sanitize ? "on" : "off"} active={selected() === "sanitize"} />,
          },
        ]),
  ])

  return (
    <DialogSelect
      title="Export session"
      renderFilter={false}
      options={options()}
      onMove={(option) => setSelected(option.value)}
      actions={[
        {
          command: "dialog.export.copy",
          title: "copy",
          bind: "c",
          selection: "none",
          group: "primary",
          onTrigger: () => confirm("copy"),
        },
      ]}
      footerHints={[{ title: "save to file", label: "enter", group: "primary" }]}
      bindings={[
        { bind: "left", title: "Previous value", group: "Dialog", run: () => change(selected()) },
        { bind: "right", title: "Next value", group: "Dialog", run: () => change(selected()) },
        { bind: "space", title: "Change export option", group: "Dialog", run: () => change(selected()) },
        { bind: "return", title: "Save to file", group: "Dialog", run: () => confirm("export") },
      ]}
    />
  )
}

function LegacyDialogExportOptions(props: DialogExportOptionsProps) {
  const theme = useTheme().surface("dialog")
  // Same field styling as the question form: only the focused row is highlighted, and the
  // mark alone shows what's checked.
  const markColor = (active: boolean, checked: boolean) =>
    active ? theme.text.formfield.focused : checked ? theme.text.formfield.selected : theme.text.muted
  const labelColor = (active: boolean) => (active ? theme.text.formfield.focused : theme.text.formfield.base)
  const [store, setStore] = createStore({
    format: "markdown" as ExportFormat,
    thinking: props.defaultThinking,
    tools: true,
    sanitize: false,
    active: "markdown" as Active,
  })

  const confirm = (action: "copy" | "export") =>
    props.onConfirm?.({
      action,
      format: store.format,
      thinking: store.thinking,
      tools: store.tools,
      sanitize: store.sanitize,
    })

  const activate = () => {
    if (store.active === "markdown" || store.active === "json") {
      setStore("format", store.active)
      return
    }
    if (store.active === "thinking") setStore("thinking", !store.thinking)
    if (store.active === "tools") setStore("tools", !store.tools)
    if (store.active === "sanitize") setStore("sanitize", !store.sanitize)
    if (store.active === "copy" || store.active === "export") confirm(store.active)
  }

  const move = (offset: number) => {
    const options: Active[] =
      store.format === "markdown" ? ["markdown", "json", "thinking", "tools"] : ["markdown", "json", "sanitize"]
    const order: Active[] = [...options, "copy", "export"]
    setStore("active", order[(order.indexOf(store.active) + offset + order.length) % order.length])
  }

  Keymap.createLayer(() => ({
    mode: "modal",
    commands: [
      { bind: "tab", title: "Next export option", group: "Dialog", run: () => move(1) },
      { bind: "shift+tab", title: "Previous export option", group: "Dialog", run: () => move(-1) },
      {
        bind: "return",
        title: "Select export option",
        group: "Dialog",
        run: activate,
      },
    ],
  }))

  const selectFormat = (format: ExportFormat) => {
    setStore("format", format)
    setStore("active", format)
  }

  return (
    <DialogLayout
      header={<DialogHeader title="Export session" />}
      legacyFooter={
        <box flex"#;
