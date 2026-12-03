//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/storybook/session-location-missing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Plugin } from "@romacode/plugin/tui"
//   import { useTerminalDimensions } from "@romatui/solid"
//   import { TextAttributes } from "@romatui/core"
//   import { createSignal } from "solid-js"
//   import { DialogWorkspaces } from "../../../component/dialog-workspaces"
//   import { SessionLocationUnavailable } from "../../../routes/session/location-missing"
//   import type { Story } from "./index"
//   import { StoryFooter } from "./footer"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sessionLocationMissingStory_SOURCE: &str = r#"{
  id: "session-location-missing",
  title: "Missing session directory",
  render: (context) => <SessionLocationMissingStory context={context} />,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const directory = "/Users/kit/code/open-source/romacode-workerd-profile"

function SessionLocationMissingStory(props: { context: Plugin.Context }) {
  const dimensions = useTerminalDimensions()
  const theme = props.context.theme
  const [message, setMessage] = createSignal("Choose another directory to continue")
  const open = () =>
    props.context.ui.dialog.show(() => (
      <DialogWorkspaces
        projectID="fixture-project"
        initialDirectories={[
          { directory: "/Users/kit/code/open-source/romacode" },
          {
            directory: "/Users/kit/code/open-source/romacode-instruction-rename",
            strategy: "git_worktree",
          },
        ]}
        fixture
        onSelect={(selection) => {
          if (selection.type !== "directory") return
          setMessage(`Selected ${selection.directory}`)
          props.context.ui.dialog.clear()
        }}
      />
    ))

  props.context.keymap.layer(() => ({
    commands: [
      {
        bind: "escape",
        title: "Back to storybook",
        group: "Storybook",
        run: () => props.context.ui.router.navigate({ type: "plugin", name: "storybook" }),
      },
    ],
  }))

  return (
    <box width={dimensions().width} height={dimensions().height} backgroundColor={theme.background.raised.base}>
      <box paddingLeft={2} paddingRight={2} paddingTop={1} flexGrow={1}>
        <text fg={theme.text.base} attributes={TextAttributes.BOLD}>
          Workerd Modal workspace driver
        </text>
        <text fg={theme.text.muted}>build · GPT-5.6 Sol (high)</text>
        <box height={1} />
        <text fg={theme.text.base}>You</text>
        <text fg={theme.text.muted}>Test the mounted workspace and verify the deployment.</text>
        <box height={1} />
        <text fg={theme.text.base}>Build · GPT-5.6 Sol (high)</text>
        <text fg={theme.text.muted}>The deployment is verified and the worktree is clean.</text>
        <box flexGrow={1} />
        <SessionLocationUnavailable directory={directory} onMove={open} />
      </box>
      <StoryFooter
        context={props.context}
        title="storybook / missing session directory"
        status={message()}
        controls={[
          { shortcut: "enter", label: "confirm" },
          { shortcut: "esc", label: "back" },
        ]}
      />
    </box>
  )
}"#;
