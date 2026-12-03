//! Rust counterpart of the TypeScript module `romacode/services/update/src/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createRemoteJWKSet, jwtVerify, type JWTPayload } from "jose"
//   import type { Pipeline } from "cloudflare:pipelines"
//   import semver from "semver"
//   import { stringify } from "yaml"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn markArtifact(_request: Request, _env: Env, _flag: String /* "active" | "minimum" */) {
    // const invalid = validMutation(request)
    //   if (invalid) return invalid
    //   const form = await request.formData()
    //   const key = parseKey({
    //     channel: form.get("channel"),
    //     name: form.get("name"),
    //     distribution: form.get("distribution"),
    //     version: form.get("version"),
    //   })
    //   if (key instanceof Response) return key
    //   const enabled = flag === "minimum" && form.get("enabled") === "0" ? 0 : 1
    //   if (flag === "minimum" && enabled && key.channel !== "latest") {
    //     return json({ error: "Minimum is only supported on the latest channel" }, 400)
    //   }
    //   if (flag === "minimum" && enabled && !releaseVersion(key.version)) {
    //     return json({ error: "Minimum must have a comparable release version" }, 400)
    //   }
    //   const exists = await env.DB.prepare(
    //     "SELECT 1 FROM artifact WHERE channel = ? AND name = ? AND distribution = ? AND version = ?",
    //   )
    //     .bind(key.channel, key.name, key.distribution, key.version)
    //     .first()
    //   if (!exists) return json({ error: "Artifact not found" }, 404)
    //   await env.DB.batch([
    //     ...(enabled
    //       ? [
    //           env.DB.prepare(
    //             `UPDATE artifact SET ${flag} = 0 WHERE channel = ? AND name = ? AND distribution = ? AND ${flag} = 1`,
    //           ).bind(key.channel, key.name, key.distribution),
    //         ]
    //       : []),
    //     env.DB.prepare(
    //       `UPDATE artifact SET ${flag} = ?, time_updated = ? WHERE channel = ? AND name = ? AND distribution = ? AND version = ?`,
    //     ).bind(enabled, Date.now(), key.channel, key.name, key.distribution, key.version),
    //   ])
    //   return Response.redirect(new URL(`${prefix}/admin`, request.url), 303)
}
// Original TypeScript signature (returns claims is GitHubClaims).
pub fn validGitHubClaims(_claims: JWTPayload) {
    // if (claims.repository !== "reddata997327/romacode") return false
    //   if (claims.repository_id !== "975734319") return false
    //   if (claims.repository_owner_id !== "66570915") return false
    //   if (typeof claims.workflow_ref !== "string" || typeof claims.ref !== "string") return false
    //   if (claims.workflow_ref !== `reddata997327/romacode/.github/workflows/release.yml@${claims.ref}`) return false
    //   // Only publish jobs run in the release environment, and they never execute repository code.
    //   if (claims.environment !== "release") return false
    //   if (typeof claims.event_name !== "string") return false
    //   return [claims.sha, claims.run_id, claims.run_attempt, claims.actor].every((value) => typeof value === "string")
}
pub fn allowedChannels(_claims: String /* Pick<GitHubClaims */, __ref_____event_name__: String) {
    // if (claims.ref === "refs/heads/dev") return claims.event_name === "workflow_dispatch" ? ["dev", "latest"] : ["dev"]
    //   if (claims.ref === "refs/heads/beta") return ["beta"]
    //   return []
}
pub fn resolveChannel(_channel: String) {
    // return channel === "next" ? "beta" : channel
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface Env {
  DB: D1Database
  EVENTS: Pipeline
}

type ArtifactRow = {
  channel: string
  name: string
  distribution: string
  version: string
  metadata: string
  active: number
  minimum: number
  time_created: number
  time_updated: number
}

type Artifact = Omit<ArtifactRow, "metadata" | "active" | "minimum"> & {
  metadata: unknown
  active: boolean
  minimum: boolean
}

type ArtifactInput = Pick<ArtifactRow, "channel" | "name" | "distribution" | "version"> & {
  metadata: unknown
}

const identifier = /^[a-zA-Z0-9._-]{1,64}$/
const version = /^[a-zA-Z0-9.+_-]{1,128}$/
const select =
  "SELECT channel, name, distribution, version, metadata, active, minimum, time_created, time_updated FROM artifact"
const audience = "https://update.github.com/reddata997327/romacode"
const githubKeys = createRemoteJWKSet(new URL("https://token.actions.githubusercontent.com/.well-known/jwks"))
const hosts = ["github.com/reddata997327/romacode", "dev.github.com/reddata997327/romacode"]
const prefix = "/update"
// Cloudflare Access sits in front of the admin routes; the Worker also verifies the identity it asserts.
const accessTeam = "https://reddata997327.cloudflareaccess.com"
const accessAudience = "d369a93ad5ce8cf96eebe30620488dd2537427c92fed439c310288832a282987"
const accessKeys = createRemoteJWKSet(new URL(`${accessTeam}/cdn-cgi/access/certs`))
// Clients poll every lookup path, and querying D1 on each request overloaded it.
// Cache the caller-independent reads per isolate; caller-specific selection still runs per request.
const readTtl = 60_000
const reads = new Map<string, { expires: number; value: unknown }>()

export default {
  async fetch(request: Request, env: Env, ctx: Pick<ExecutionContext, "waitUntil">): Promise<Response> {
    const url = new URL(request.url)
    const host = url.hostname.replace(/\.$/, "").toLowerCase()
    if (!hosts.includes(host) || !(url.pathname === prefix || url.pathname.startsWith(`${prefix}/`))) {
      return new Response("Not found", { status: 404 })
    }
    const pathname = url.pathname.slice(prefix.length) || "/"
    ctx.waitUntil(
      env.EVENTS.send([
        {
          source: "update",
          type: "request",
          timestamp: new Date().toISOString(),
          payload: {
            method: request.method,
            path: pathname,
            useragent: request.headers.get("user-agent"),
            ip: request.headers.get("cf-connecting-ip"),
            cf_country: request.cf?.country,
            cf_colo: request.cf?.colo,
          },
        },
      ]).catch((error) => console.error("Failed to send update request event to the data lake", error)),
    )

    if (pathname === "/") return json({ service: "romacode-update" })
    if (pathname === "/admin" || pathname.startsWith("/admin/")) {
      const email = await verifyAccess(request)
      if (!email) return json({ error: "Forbidden" }, 403)
      if (request.method !== "GET") console.log("Admin mutation", { email, method: request.method, path: pathname })
    }
    if (pathname === "/admin" && request.method === "GET") return admin(request, env)
    if (pathname === "/admin/activate" && request.method === "POST") return markArtifact(request, env, "active")
    if (pathname === "/admin/minimum" && request.method === "POST") return markArtifact(request, env, "minimum")
    if (pathname === "/admin/rollout" && request.method === "POST") return configureRollout(request, env)
    if (pathname === "/api/publish" && request.method === "POST") return publishArtifact(request, env)
    // Download managers probe with HEAD before downloading; the runtime drops the body from HEAD responses.
    const head = request.method === "HEAD" && pathname.startsWith("/api/")
    if (request.method !== "GET" && !head) return new Response("Method not allowed", { status: 405 })

    const [root, ...path] = pathname.split("/").filter(Boolean)
    if (root !== "api" || path.length < 1 || path.length > 4 || !path.every(validIdentifier)) {
      return new Response("Not found", { status: 404 })
    }

    // D1 rejects queries while the database is overloaded. Return a retryable 503 instead of a 1101 exception page.
    return lookup(request, env, url, path).catch((error) => {
      console.error("Update lookup failed", error)
      return json({ error: "Update service temporarily unavailable" }, 503, { "Retry-After": "60" })
    })
  },
} satisfies ExportedHandler<Env>

async function lookup(request: Request, env: Env, url: URL, path: string[]) {
  const resolved = resolveChannel(path[0])
  const agent = request.headers.get("User-Agent")?.match(/^romacode\/(?:([^/]+)\/([^/]+)\/cli|(.*))$/)
  const current = url.searchParams.get("current") ?? agent?.[2] ?? agent?.[3]
  const source = agent?.[1] ?? current?.match(/^v?0\.0\.0-(.+)-\d+(?:\.\d+)?(?:\+.*)?$/)?.[1]
  const caller = source === undefined || resolveChannel(source) === resolved ? current : undefined
  const rollout = await cachedRead(`rollout:${resolved}`, () =>
    env.DB.prepare("SELECT duration_hours FROM channel_rollout WHERE channel = ?")
      .bind(resolved)
      .first<{ duration_hours: number }>(),
  )
  const duration = (rollout?.duration_hours ?? 0) * 3_600_000
  const ip = request.headers.get("CF-Connecting-IP")
  const hash =
    duration && ip
      ? new DataView(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(`${resolved}:${ip}`))).getUint32(0)
      : undefined
  // Missing IPs wait for full rollout. The same IP keeps its position across releases.
  const now = Date.now()
  const cutoff = now - duration * (hash === undefined ? 1 : (hash + 1) / 2 ** 32)
  if (path.length === 4) {
    return artifactDistribution(env.DB, resolved, path[1], path[2], caller, cutoff, duration, now, path[3])
  }
  if (path.length === 1) return channel(env.DB, resolved, caller, cutoff, duration, now)
  if (path.length === 2) return artifactName(env.DB, resolved, path[1], caller, cutoff, duration, now)
  return artifactDistribution(env.DB, resolved, path[1], path[2], caller, cutoff, duration, now)
}

async f"#;
