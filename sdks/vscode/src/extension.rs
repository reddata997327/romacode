//! Rust counterpart of the TypeScript module `romacode/sdks/vscode/src/extension.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import * as vscode from "vscode"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn deactivate() {
    //
}
pub fn activate(_context: String /* vscode.ExtensionContext */) {
    // const openNewTerminalDisposable = vscode.commands.registerCommand("romacode.openNewTerminal", async () => {
    //     await openTerminal()
    //   })
    //
    //   const openTerminalDisposable = vscode.commands.registerCommand("romacode.openTerminal", async () => {
    //     // An romacode terminal already exists => focus it
    //     const existingTerminal = vscode.window.terminals.find((t) => t.name === TERMINAL_NAME)
    //     if (existingTerminal) {
    //       existingTerminal.show()
    //       return
    //     }
    //
    //     await openTerminal()
    //   })
    //
    //   let addFilepathDisposable = vscode.commands.registerCommand("romacode.addFilepathToTerminal", async () => {
    //     const fileRef = getActiveFile()
    //     if (!fileRef) {
    //       return
    //     }
    //
    //     const terminal = vscode.window.activeTerminal
    //     if (!terminal) {
    //       return
    //     }
    //
    //     if (terminal.name === TERMINAL_NAME) {
    //       terminal.sendText(fileRef, false)
    //       terminal.show()
    //     }
    //   })
    //
    //   context.subscriptions.push(openNewTerminalDisposable, openTerminalDisposable, addFilepathDisposable)
    //
    //   async function openTerminal() {
    //     // Create a new terminal in split screen
    //     const terminal = vscode.window.createTerminal({
    //       name: TERMINAL_NAME,
    //       iconPath: {
    //         light: vscode.Uri.file(context.asAbsolutePath("images/button-dark.svg")),
    //         dark: vscode.Uri.file(context.asAbsolutePath("images/button-light.svg")),
    //       },
    //       location: {
    //         viewColumn: vscode.ViewColumn.Beside,
    //         preserveFocus: false,
    //       },
    //       env: {
    //         ROMACODE_CALLER: "vscode",
    //       },
    //     })
    //
    //     terminal.show()
    //     terminal.sendText("romacode")
    //   }
    //
    //   function getActiveFile() {
    //     const activeEditor = vscode.window.activeTextEditor
    //     if (!activeEditor) {
    //       return
    //     }
    // // ... (truncated 32 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// This method is called when your extension is deactivated



const TERMINAL_NAME = "romacode"


}"#;
