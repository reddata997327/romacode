//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/partial-json.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { decodeJson } from "../../utils/json.js"
//   import { Allow } from "./partial-json-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct PartialJSON {
}

impl PartialJSON {
}
#[derive(Debug, Clone, Default)]
pub struct MalformedJSON {
}

impl MalformedJSON {
}
// Original TypeScript signature (returns unknown).
pub fn parseJSON(_jsonString: String, _allowPartial___Allow_ALL: String) {
    // if (typeof jsonString !== "string") throw new TypeError(`expecting str, got ${typeof jsonString}`)
    //   const input = jsonString.trim()
    //   if (!input) throw new Error(`${jsonString} is empty`)
    //   try {
    //     return decodeJson(input)
    //   } catch {}
    //
    //   const repaired = repairJSON(input)
    //   if (repaired !== input) {
    //     try {
    //       return decodeJson(repaired)
    //     } catch {}
    //   }
    //
    //   try {
    //     return _parseJSON(input, allowPartial)
    //   } catch (error) {
    //     if (repaired !== input) return _parseJSON(repaired, allowPartial)
    //     throw error
    //   }
}
pub const parse_SOURCE: &str = r#"parseJSON"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/*
 * Adapted from partial-json by the Promplate Dev Team:
 * https://github.com/promplate/partial-json-parser-js
 *
 * MIT License
 *
 * Copyright (c) 2023 Promplate Dev Team
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */









const decodeJsonString = Schema.decodeUnknownSync(Schema.fromJsonString(Schema.String))

/** Parse complete or incomplete JSON, restricted by the supplied partial-value flags. */


const repairJSON = (input: string) => {
  let repaired = ""
  let quoted = false

  for (let index = 0; index < input.length; index++) {
    const character = input[index]
    if (!quoted) {
      repaired += character
      if (character === '"') quoted = true
      continue
    }

    if (character === '"') {
      repaired += character
      quoted = false
      continue
    }

    if (character === "\\") {
      const next = input[index + 1]
      if (next === "u" && /^[0-9a-fA-F]{4}$/.test(input.slice(index + 2, index + 6))) {
        repaired += input.slice(index, index + 6)
        index += 5
        continue
      }
      if (next !== undefined && '"\\/bfnrtu'.includes(next)) {
        repaired += `\\${next}`
        index++
        continue
      }
      repaired += "\\\\"
      continue
    }

    const code = character.charCodeAt(0)
    repaired += code <= 0x1f ? `\\u${code.toString(16).padStart(4, "0")}` : character
  }

  return repaired
}

const _parseJSON = (jsonString: string, allow: number) => {
  const length = jsonString.length
  let index = 0

  const markPartialJSON = (message: string): never => {
    throw new PartialJSON(`${message} at position ${index}`)
  }

  const throwMalformedError = (message: string): never => {
    throw new MalformedJSON(`${message} at position ${index}`)
  }

  const parseAny = (): unknown => {
    skipBlank()
    if (index >= length) markPartialJSON("Unexpected end of input")
    if (jsonString[index] === '"') return parseStr()
    if (jsonString[index] === "{") return parseObj()
    if (jsonString[index] === "[") return parseArr()
    if (
      jsonString.substring(index, index + 4) === "null" ||
      (Allow.NULL & allow && length - index < 4 && "null".startsWith(jsonString.substring(index)))
    ) {
      index += 4
      return null
    }
    if (
      jsonString.substring(index, index + 4) === "true" ||
      (Allow.BOOL & allow && length - index < 4 && "true".startsWith(jsonString.substring(index)))
    ) {
      index += 4
      return true
    }
    if (
      jsonString.substring(index, index + 5) === "false" ||
      (Allow.BOOL & allow && length - index < 5 && "false".startsWith(jsonString.substring(index)))
    ) {
      index += 5
      return false
    }
    if (
      jsonString.substring(index, index + 8) === "Infinity" ||
      (Allow.INFINITY & allow && length - index < 8 && "Infinity".startsWith(jsonString.substring(index)))
    ) {
      index += 8
      return Infinity
    }
    if (
      jsonString.substring(index, index + 9) === "-Infinity" ||
      (Allow._INFINITY & allow &&
        1 < length - index &&
        length - index < 9 &&
        "-Infinity".startsWith(jsonString.substring(index)))
    ) {
      index += 9
      return -Infinity
    }
    if (
      jsonString.substring(index, index + 3) === "NaN" ||
      (Allow.NAN & allow && length - index < 3 && "NaN".startsWith(jsonString.substring(index)))
    ) {
      index += 3
      return NaN
    }
    return parseNum()
  }

  const parseStr = (): string => {
    const start = index
    let escape = false
    index++
    while (index < length && (jsonString[index] !== '"' || (escape && jsonString[index - 1] === "\\"))) {
      escape = jsonString[index] === "\\" ? !escape : false
      index++
    }
    if (jsonString.charAt(index) === '"') {
      try {
        return decodeJsonString(jsonString.substring(start, ++index - Number(escape)))
      } catch (error) {
        throwMalformedError(String(error))
      }
    }
    if (Allow.STR & allow) {
      try {
        return decodeJsonString(`${jsonString.substring(start, index - Number(escape))}"`)
      } catch {
        return decodeJsonString(`${jsonString.substring(start, jsonString.lastIndexOf("\\"))}"`)
      }
    }
    return markPartialJSON("Unterminated string literal")
  }

  const parseObj = (): Record<string, unknown> => {
    index++
    skipBlank()
    const object: Record<string, unknown> = {}
    try {
      while (jsonString[index] !== "}") {
        skipBlank()
        if (index >= length && Allow.OBJ & allow) return object
        const key = parseStr()
        skipBlank()
        index++
        try {
          Object.defineProperty(object, key, {
            value: parseAny(),
            enumerable: true,
            configurable: true,
            writable: true,
          })
        } catch (error) {
          if (Allow.OBJ & allow) return object
          throw error
        }
        skipBlank()
        if (jsonString[index] === ",") index++
      }
    } catch"#;
