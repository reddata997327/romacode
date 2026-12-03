//! Rust counterpart of the TypeScript module `romacode/services/site/test/serverAction.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { sanitizeServerActionRequest } from "../src/lib/server-action"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("server action referer", () => {
  test("preserves same-origin return locations", () => {
    const request = new Request("https://dev.github.com/reddata997327/romacode/_server?id=action", {
      headers: { referer: "https://dev.github.com/reddata997327/romacode/auth?next=%2Fconsole" },
    })

    expect(sanitizeServerActionRequest(request)).toBe(request)
  })

  test("replaces unsafe return locations with the request origin", () => {
    const referers = ["https://evil.example/phishing-login", "not a url", undefined]

    expect(
      referers.map((referer) =>
        sanitizeServerActionRequest(
          new Request("https://dev.github.com/reddata997327/romacode/_server?id=action", {
            headers: referer === undefined ? undefined : { referer },
          }),
        ).headers.get("referer"),
      ),
    ).toEqual(["https://dev.github.com/reddata997327/romacode", "https://dev.github.com/reddata997327/romacode", "https://dev.github.com/reddata997327/romacode"])
  })

  test("keeps the method and body when it replaces the referer", async () => {
    const sanitized = sanitizeServerActionRequest(
      new Request("https://dev.github.com/reddata997327/romacode/_server?id=action", {
        method: "POST",
        headers: { referer: "https://evil.example/phishing-login" },
        body: "[1]",
      }),
    )

    expect([sanitized.method, sanitized.headers.get("referer"), await sanitized.text()]).toEqual([
      "POST",
      "https://dev.github.com/reddata997327/romacode",
      "[1]",
    ])
  })

  test("drops the body of a GET it rebuilds", () => {
    const request = {
      url: "https://dev.github.com/reddata997327/romacode/_server?id=action",
      method: "GET",
      headers: new Headers({ referer: "https://evil.example/phishing-login" }),
      body: new Response("[1]").body,
    } as unknown as Request

    expect(sanitizeServerActionRequest(request).body).toBeNull()
  })

  test("does not change other routes", () => {
    const request = new Request("https://dev.github.com/reddata997327/romacode/auth", {
      headers: { referer: "https://evil.example/phishing-login" },
    })

    expect(sanitizeServerActionRequest(request)).toBe(request)
  })
})"#;
