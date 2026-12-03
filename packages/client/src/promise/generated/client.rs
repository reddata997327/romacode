//! Rust counterpart of the TypeScript module `romacode/packages/client/src/promise/generated/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import { ClientError } from "./client-error.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientOptions {
    pub baseUrl: String,
    pub fetch: Option<String /* typeof globalThis.fetch */>,
    pub headers: Option<String /* RequestInit["headers"] */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestOptions {
    pub signal: Option<AbortSignal>,
    pub headers: Option<String /* RequestInit["headers"] */>,
    pub onActivity: Option<String /* () => void */>,
}
pub fn make(_options: ClientOptions) {
    // const fetch = options.fetch ?? globalThis.fetch
    //
    //   const prepare = (descriptor: RequestDescriptor, requestOptions?: RequestOptions) => {
    //     // A leading slash would replace any path prefix on baseUrl, so join relative to it.
    //     const baseUrl = new URL(options.baseUrl)
    //     if (!baseUrl.pathname.endsWith("/")) baseUrl.pathname += "/"
    //     const url = new URL(descriptor.path.slice(1), baseUrl)
    //     for (const [key, value] of Object.entries(descriptor.query ?? {})) appendQuery(url.searchParams, key, value)
    //     const headers = new Headers(options.headers)
    //     for (const [key, value] of Object.entries(descriptor.headers ?? {})) {
    //       if (value !== undefined && value !== null) headers.set(key, String(value))
    //     }
    //     for (const [key, value] of new Headers(requestOptions?.headers)) headers.set(key, value)
    //     if (descriptor.body !== undefined && !headers.has("content-type"))
    //       headers.set("content-type", descriptor.binaryBody ? "application/octet-stream" : "application/json")
    //     return {
    //       url,
    //       init: {
    //         method: descriptor.method,
    //         signal: requestOptions?.signal,
    //         headers,
    //         body:
    //           descriptor.body === undefined
    //             ? undefined
    //             : descriptor.binaryBody
    //               ? (descriptor.body as RequestInit["body"])
    //               : JSON.stringify(descriptor.body),
    //       } satisfies RequestInit,
    //     }
    //   }
    //
    //   const execute = async (descriptor: RequestDescriptor, requestOptions?: RequestOptions) => {
    //     try {
    //       const prepared = prepare(descriptor, requestOptions)
    //       return await fetch(prepared.url, prepared.init)
    //     } catch (cause) {
    //       throw new ClientError("Transport", { cause })
    //     }
    //   }
    //
    //   const responseError = async (response: Response, descriptor: RequestDescriptor): Promise<never> => {
    //     if (descriptor.declaredStatuses.includes(response.status))
    //       throw declared((await json(response)) as DeclaredErrorBody)
    //     try {
    //       await response.body?.cancel()
    //     } catch {}
    //     throw new ClientError("UnexpectedStatus", { cause: { status: response.status }, detail: String(response.status) })
    //   }
    //
    //   const request = async <A>(descriptor: RequestDescriptor, requestOptions?: RequestOptions): Promise<A> => {
    //     const response = await execute(descriptor, requestOptions)
    //     if (response.status !== descriptor.successStatus) return responseError(response, descriptor)
    //     if (descriptor.binary) return new Uint8Array(await response.arrayBuffer()) as A
    //     if (descriptor.empty) {
    //       try {
    //         await response.body?.cancel()
    //       } catch {}
    //       return undefined as A
    //     }
    //     return (await json(response)) as A
    // // ... (truncated 2765 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface RequestDescriptor {
  readonly method: string
  readonly path: string
  readonly query?: Record<string, unknown>
  readonly headers?: Record<string, unknown>
  readonly body?: unknown
  readonly binaryBody?: true
  readonly successStatus: number
  readonly declaredStatuses: ReadonlyArray<number>
  readonly empty: boolean
  readonly binary?: true
}

const maxSseEventBytes = 16 * 1024 * 1024



function encodePath(value: string): string {
  return value.split("/").map(encodeURIComponent).join("/")
}

function appendQuery(params: URLSearchParams, key: string, value: unknown): void {
  if (value === undefined) return
  if (value === null) {
    params.append(key, "null")
    return
  }
  if (Array.isArray(value)) {
    for (const item of value) appendQuery(params, key, item)
    return
  }
  if (typeof value === "object") {
    for (const [child, item] of Object.entries(value)) appendQuery(params, `${key}[${child}]`, item)
    return
  }
  params.append(key, String(value))
}

async function json(response: Response): Promise<unknown> {
  if (!isContentType(response, "application/json") && !response.headers.get("content-type")?.includes("+json")) {
    try {
      await response.body?.cancel()
    } catch {}
    throw new ClientError("UnsupportedContentType", { detail: response.headers.get("content-type") })
  }
  let text: string
  try {
    text = await response.text()
  } catch (cause) {
    throw new ClientError("Transport", { cause })
  }
  if (text === "") throw new ClientError("MalformedResponse")
  try {
    return JSON.parse(text)
  } catch (cause) {
    throw new ClientError("MalformedResponse", { cause })
  }
}

type DeclaredErrorBody = {
  readonly _tag?: string
  readonly message?: string
  readonly data?: { readonly message?: string }
}

/** Throw declared error bodies as Errors. The body's fields stay on the error, so narrowing on `_tag` or `name` still works. */
function declared(body: DeclaredErrorBody) {
  const error = Object.assign(new Error(body.message ?? body.data?.message), body)
  if (body._tag) error.name = body._tag
  return error
}

function isContentType(response: Response, expected: string) {
  return response.headers.get("content-type")?.split(";", 1)[0]?.trim().toLowerCase() === expected
}"#;
