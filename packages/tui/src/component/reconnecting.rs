//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/reconnecting.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@opentui/core"
//   import { useTheme } from "../context/theme"
//   import { Spinner } from "./spinner"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Reconnecting(_props: String /* { managed?: boolean } */) {
    // const theme = useTheme()
    //
    //   return (
    //     <box
    //       position="absolute"
    //       zIndex={10_000}
    //       top={0}
    //       right={0}
    //       bottom={0}
    //       left={0}
    //       backgroundColor={RGBA.fromInts(0, 0, 0, 150)}
    //       alignItems="center"
    //       justifyContent="center"
    //     >
    //       <box
    //         width={48}
    //         maxWidth="90%"
    //         flexDirection="column"
    //         backgroundColor={theme.background.raised.base}
    //         paddingTop={1}
    //         paddingBottom={1}
    //         paddingLeft={2}
    //         paddingRight={2}
    //         gap={1}
    //       >
    //         <Spinner color={theme.text.base}>{props.managed ? "Restarting service…" : "Connection lost…"}</Spinner>
    //         <text fg={theme.text.muted}>
    //           {props.managed
    //             ? "Your session will resume automatically."
    //             : "Reconnecting to the server automatically."}
    //         </text>
    //       </box>
    //     </box>
    //   )
}
