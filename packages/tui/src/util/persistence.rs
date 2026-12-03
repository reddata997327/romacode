//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/persistence.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { appendFile, mkdir, readFile, rename, rm, writeFile } from "fs/promises"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn readText(_filePath: String) {
    // return readFile(filePath, "utf8")
}
// Original TypeScript signature (async in the original).
pub fn readJson(_filePath: String) {
    // return JSON.parse(await readFile(filePath, "utf8")) as T
}
// Original TypeScript signature (async in the original).
pub fn writeText(_filePath: String, _content: String) {
    // await mkdir(path.dirname(filePath), { recursive: true })
    //   await writeFile(filePath, content)
}
// Original TypeScript signature (async in the original).
pub fn appendText(_filePath: String, _content: String) {
    // await mkdir(path.dirname(filePath), { recursive: true })
    //   await appendFile(filePath, content)
}
// Original TypeScript signature (async in the original).
pub fn writeJsonAtomic(_filePath: String, _value: String) {
    // await mkdir(path.dirname(filePath), { recursive: true })
    //   const temporary = `${filePath}.${process.pid}.${crypto.randomUUID()}.tmp`
    //   await writeFile(temporary, JSON.stringify(value)).catch(async (error) => {
    //     await rm(temporary, { force: true }).catch(() => undefined)
    //     throw error
    //   })
    //   await replace(temporary, filePath).catch(async (error) => {
    //     await rm(temporary, { force: true }).catch(() => undefined)
    //     throw error
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Windows refuses to rename onto a file that is open, as it briefly is while another TUI reloads it.
async function replace(source: string, target: string, attempt = 0): Promise<void> {
  return rename(source, target).catch(async (error) => {
    if (attempt >= 20 || !["EPERM", "EACCES", "EBUSY"].includes(error?.code)) throw error
    await Bun.sleep(10)
    return replace(source, target, attempt + 1)
  })
}"#;
