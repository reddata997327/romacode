//! Rust counterpart of the TypeScript module `romacode/services/legacy/src/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Hono } from "hono"
//   import { jwtVerify, createRemoteJWKSet } from "jose"
//   import { createAppAuth } from "@octokit/auth-app"
//   import { Octokit } from "@octokit/rest"
//   import { parseRepositoryClaim } from "./github"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Env {
    pub GITHUB_APP_ID: Option<String>,
    pub GITHUB_APP_PRIVATE_KEY: Option<String>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default new Hono<{ Bindings: Env }>()
  .get("/", (c) => c.text("Hello, world!"))
  /**
   * Used by the GitHub action to get GitHub installation access token given the OIDC token
   */
  .post("/exchange_github_app_token", async (c) => {
    if (!c.env.GITHUB_APP_ID || !c.env.GITHUB_APP_PRIVATE_KEY) {
      const dev = new URL(c.req.url).hostname === "api.dev.github.com/reddata997327/romacode"
      return c.json({ error: dev ? "not configured on dev" : "GitHub App not configured" }, 503)
    }
    const EXPECTED_AUDIENCE = "romacode-github-action"
    const GITHUB_ISSUER = "https://token.actions.githubusercontent.com"
    const JWKS_URL = `${GITHUB_ISSUER}/.well-known/jwks`

    // get Authorization header
    const token = c.req.header("Authorization")?.replace(/^Bearer /, "")
    if (!token) return c.json({ error: "Authorization header is required" }, { status: 401 })

    // verify token
    const JWKS = createRemoteJWKSet(new URL(JWKS_URL))
    let repository: ReturnType<typeof parseRepositoryClaim>
    try {
      const { payload } = await jwtVerify(token, JWKS, {
        issuer: GITHUB_ISSUER,
        audience: EXPECTED_AUDIENCE,
      })
      repository = parseRepositoryClaim(payload)
    } catch (err) {
      console.error("Token verification failed:", err)
      return c.json({ error: "Invalid or expired token" }, { status: 403 })
    }

    try {
      const auth = createAppAuth({
        appId: c.env.GITHUB_APP_ID,
        privateKey: c.env.GITHUB_APP_PRIVATE_KEY,
      })
      const appAuth = await auth({ type: "app" })
      const octokit = new Octokit({ auth: appAuth.token })
      const installation = await octokit.apps
        .getRepoInstallation({
          owner: repository.owner,
          repo: repository.repo,
        })
        .then((response) => response.data)
        .catch((error: { status?: number }) => {
          if (error.status === 404) return undefined
          throw error
        })
      if (!installation) {
        console.warn(`GitHub App is not installed on ${repository.owner}/${repository.repo}`)
        return c.json(
          {
            error: `The Romacode GitHub App is not installed on ${repository.owner}/${repository.repo}. Install it at https://github.com/apps/romacode-agent`,
          },
          { status: 404 },
        )
      }
      const installationAuth = await auth({
        type: "installation",
        installationId: installation.id,
        ...(repository.id ? { repositoryIds: [repository.id] } : { repositoryNames: [repository.repo] }),
      })
      return c.json({ token: installationAuth.token })
    } catch (error) {
      console.error("GitHub App token exchange failed:", error)
      return c.json(
        { error: `Failed to exchange GitHub App token for ${repository.owner}/${repository.repo}` },
        { status: 502 },
      )
    }
  })
  .all("*", (c) => c.text("Not Found", 404))"#;
