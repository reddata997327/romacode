//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/presentation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { logo } from "../logo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SessionEpilogue = String /* { readonly title: string */; // original: type SessionEpilogue = { readonly title: string
pub fn epilogue(_input: String /* { readonly session?: SessionEpilogue; readonly updatedVersion?: string } */) {
    // if (!input.session && !input.updatedVersion) return
    //   const row = (label: string, value: string) => `  ${dim}${label.padEnd(10, " ")}${reset}${bold}${value}${reset}`
    //   return [
    //     ...wordmark("  "),
    //     "",
    //     ...(input.updatedVersion
    //       ? [`  ${dim}Run ${reset}${bold}romacode${reset}${dim} to use ${reset}${bold}${input.updatedVersion}${reset}`, ""]
    //       : []),
    //     ...(input.session
    //       ? [row("Session", input.session.title), row("Continue", `romacode -s ${input.session.sessionID}`), ""]
    //       : []),
    //   ].join("\n")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const reset = "\x1b[0m"
const bold = "\x1b[1m"
const dim = "\x1b[90m"

function wordmark(pad = "") {
  const draw = (line: string, fg: string, shadow: string, bg: string) =>
    [...line]
      .map((char) => {
        if (char === "_") return `${bg} ${reset}`
        if (char === "^") return `${fg}${bg}▀${reset}`
        if (char === "~") return `${shadow}▀${reset}`
        if (char === " ") return " "
        return `${fg}${char}${reset}`
      })
      .join("")

  return logo.left.map((line, index) => {
    const left = draw(line, dim, "\x1b[38;5;235m", "\x1b[48;5;235m")
    const right = draw(logo.right[index] ?? "", reset, "\x1b[38;5;238m", "\x1b[48;5;238m")
    return `${pad}${left} ${right}`
  })
}

 readonly sessionID?: string }

// Printed after the TUI closes."#;
