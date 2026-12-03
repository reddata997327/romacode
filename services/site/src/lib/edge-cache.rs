//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/edge-cache.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { getRequestEvent } from "solid-js/web"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn edgeCache() {
    // if (import.meta.env.DEV) return
    //   return (globalThis as { caches?: { default?: Cache } }).caches?.default
}
pub fn background(_work: String) {
    // const done = work.catch((error) => console.error("background work failed", error))
    //   getRequestEvent()?.nativeEvent.waitUntil(done)
}
pub fn staleValue(_options______key__string___freshFor__number___wait__number___load________Promise_T___undefined____fallback________Promise_T___undefined____T___undefined_______False_when_the_page_reads_fine_without_the_value__the_status_bars___so_its_HTML_may_still_be_kept_______marksStandIn___boolean__: String) {
    // // Only settled values are shared between requests: a promise never settles once the request that
    //   // made it has ended. A refresh marks `tried` when it starts, so other reads don't start their own
    //   // until the retry window passes, and one whose request ended can't block the next.
    //   const state: {
    //     value?: T
    //     time: number
    //     tried: number
    //     stored?: boolean
    //   } = {
    //     time: 0,
    //     tried: 0,
    //   }
    //
    //   const refresh = () => {
    //     state.tried = Date.now()
    //     return options
    //       .load()
    //       .catch(() => undefined)
    //       .then(async (value) => {
    //         if (value === undefined) {
    //           if (state.value !== undefined) state.time = Date.now()
    //           return state.value
    //         }
    //         state.value = value
    //         state.time = Date.now()
    //         await writeStored(options.key, { time: state.time, value })
    //         return value
    //       })
    //   }
    //
    //   return async function read(wait = options.wait): Promise<{ value: T | undefined; standIn: boolean }> {
    //     if (!state.stored) {
    //       const stored = await readStored<T>(options.key)
    //       state.stored = true
    //       if (stored && state.value === undefined) {
    //         state.value = stored.value
    //         state.time = stored.time
    //       }
    //     }
    //     const due =
    //       Date.now() - state.time >= options.freshFor && Date.now() - state.tried >= Math.min(options.freshFor, 60_000)
    //     if (state.value !== undefined) {
    //       if (due) background(refresh())
    //       return { value: state.value, standIn: false }
    //     }
    //     // Only the read that starts a refresh waits for it; reads while it runs, or inside the retry window
    //     // after a failed one, take the stand-in at once (feeds included), so a failing source is backed off.
    //     if (!due) return standIn()
    //     const pending = refresh()
    //     background(pending)
    //     const value = await Promise.race([pending, new Promise<undefined>((resolve) => setTimeout(resolve, wait))])
    //     if (value !== undefined) return { value, standIn: false }
    //     return standIn()
    //   }
    //
    //   async function standIn() {
    //     const event = getRequestEvent()
    //     if (event && options.marksStandIn !== false) event.locals.standIn = true
    //     return { value: await options.fallback(), standIn: true }
    //   }
}
// Original TypeScript signature (async in the original).
pub fn readStored(_key: String) {
    // const cache = edgeCache()
    //   if (!cache) return
    //   const response = await cache.match(storedRequest(key)).catch(() => undefined)
    //   return (await response?.json().catch(() => undefined)) as { time: number; value: T } | undefined
}
// Original TypeScript signature (async in the original).
pub fn writeStored(_key: String, _entry: String /* { time: number; value: unknown } */, _seconds___604800: String) {
    // const cache = edgeCache()
    //   if (!cache) return
    //   const response = new Response(JSON.stringify(entry), {
    //     headers: { "Content-Type": "application/json", "Cache-Control": `public, max-age=${seconds}` },
    //   })
    //   await cache.put(storedRequest(key), response).catch(() => {})
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Cloudflare's cache for this Worker's location (the Workers Cache API), in production only. Dev
// (Node) has no `caches.default`, and the Cache API does nothing on workers.dev.


/** Keeps the Worker alive after the response for `work` (ctx.waitUntil), without delaying the response. */


/**
 * A value from a slow outside source (GitHub, the status page) that page renders never wait on for
 * long. It comes from this isolate's memory, else Cloudflare's cache at this location (shared by the
 * location's isolates and kept for a week), else the source if it answers within `wait`, else
 * `fallback` (for example a build-time snapshot). Once the value is older than `freshFor`, the next
 * read refreshes it in the background (ctx.waitUntil). A failed refresh keeps the last good value
 * and waits out `freshFor` (a minute with no value) before asking again.
 *
 * `read(wait)` resolves to the value and whether it is a stand-in (`fallback`): renders with a
 * stand-in mark the request, so its HTML is kept at the edge for 30 seconds only (lib/html-cache.ts).
 */


function storedRequest(key: string) {
  return new Request(`https://edge-cache.romacode.internal/${key}`)
}

/** A JSON value this Worker stored at its Cloudflare location (`writeStored`), or undefined. */


/**
 * Stores a JSON value at this Cloudflare location for `seconds` (a week by default). Only this
 * Worker's code can read it: its key is on a host no visitor can request.
 */"#;
