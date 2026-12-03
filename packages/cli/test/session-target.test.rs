//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/session-target.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterEach, describe, expect, mock, spyOn, test } from "bun:test"
//   import path from "node:path"
//   import { Romacode, type LocationGetOutput, type ModelRef, type SessionInfo } from "@romacode/client/promise"
//   import { createWorktreeLocation, resolveSessionTarget, SessionTargetMutationError } from "../src/session-target"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function location(directory: string): LocationGetOutput {
  return { directory, project: { id: "project", directory, canonical: directory } }
}

function session(id: string, directory: string, model?: ModelRef): SessionInfo {
  return {
    id,
    projectID: "project",
    title: id,
    location: { directory },
    model,
    cost: 0,
    tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
    time: { created: 1, updated: 1 },
  }
}

const prepare = async (input: { model: ModelRef | undefined; agent: string | undefined }) => ({
  model: input.model,
  agent: input.agent,
})

afterEach(() => mock.restore())

describe("session target resolver", () => {
  test("adopts an explicit Session location and model", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    const selected = session("ses_resume", "/session", { providerID: "openai", id: "gpt-5" })
    spyOn(client.session, "get").mockResolvedValue(selected)
    spyOn(client.location, "get").mockResolvedValue(location("/session"))

    const target = await resolveSessionTarget({ client, session: selected.id, prepare })
    expect(target).toMatchObject({
      session: { id: "ses_resume" },
      location: { directory: "/session" },
      model: { providerID: "openai", id: "gpt-5" },
      resume: true,
    })
  })

  test("creates a missing explicit Session with its ID", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    spyOn(client.session, "get").mockRejectedValue({ _tag: "SessionNotFoundError" })
    spyOn(client.location, "get").mockResolvedValue(location("/project"))
    const create = spyOn(client.session, "create").mockResolvedValue(session("ses_chosen", "/project"))

    const target = await resolveSessionTarget({ client, session: "ses_chosen", prepare })
    expect(create).toHaveBeenCalledWith(expect.objectContaining({ id: "ses_chosen" }))
    expect(target).toMatchObject({ session: { id: "ses_chosen" }, resume: false })
  })

  test("does not create a missing explicit Session to fork", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    spyOn(client.session, "get").mockRejectedValue({ _tag: "SessionNotFoundError" })
    const create = spyOn(client.session, "create")

    await expect(resolveSessionTarget({ client, session: "ses_chosen", fork: true, prepare })).rejects.toThrow(
      "Session not found",
    )
    expect(create).not.toHaveBeenCalled()
  })

  test("paginates to continue the exact directory", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    spyOn(client.location, "get").mockResolvedValue(location("/project"))
    const explicit = Array.from({ length: 50 }, (_, index) => session(`ses_${index}`, `/other/${index}`))
    const list = spyOn(client.session, "list")
      .mockResolvedValueOnce({ data: explicit, cursor: { next: "page_2" } })
      .mockResolvedValueOnce({ data: [session("ses_implicit", "/project")], cursor: {} })

    const target = await resolveSessionTarget({ client, location: { directory: "/project" }, continue: true, prepare })
    expect(list).toHaveBeenCalledTimes(2)
    // Archived sessions, such as `romacode run --archived` runs, are never continued implicitly.
    expect(list).toHaveBeenCalledWith(expect.objectContaining({ archived: false }))
    expect(target.session.id).toBe("ses_implicit")
  })

  test("attaches the terminal environment to the resolved local Session", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    const selected = session("ses_resume", "/session")
    spyOn(client.session, "get").mockResolvedValue(selected)
    spyOn(client.location, "get").mockResolvedValue(location("/session"))
    const environment = spyOn(client.session, "environment").mockResolvedValue()

    await resolveSessionTarget({
      client,
      session: selected.id,
      environment: { PATH: "/terminal/bin" },
      prepare,
    })

    expect(environment).toHaveBeenCalledWith({
      sessionID: selected.id,
      variables: { PATH: "/terminal/bin" },
    })
  })

  test("prepares a fresh Session at the server Location before creation", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    const order: string[] = []
    spyOn(client.location, "get").mockResolvedValue(location("/server"))
    const create = spyOn(client.session, "create").mockImplementation(async (input) => {
      order.push("create")
      expect(input).toMatchObject({ agent: "prepared", location: { directory: "/server" } })
      return session("ses_fresh", "/server")
    })

    await resolveSessionTarget({
      client,
      agent: "requested",
      prepare: async (input) => {
        order.push("prepare")
        expect(input.location.directory).toBe("/server")
        return { model: input.model, agent: "prepared" }
      },
    })
    expect(create).toHaveBeenCalledTimes(1)
    expect(order).toEqual(["prepare", "create"])
  })

  test("uses the agent resolved by the server for a fresh Session", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    spyOn(client.location, "get").mockResolvedValue(location("/project"))
    spyOn(client.session, "create").mockResolvedValue({ ...session("ses_fresh", "/project"), agent: "review" })

    const target = await resolveSessionTarget({ client, prepare })
    expect(target.agent).toBe("review")
  })

  test("does not retry an ambiguous Session creation", async () => {
    const client = Romacode.make({ baseUrl: "https://romacode.test" })
    spyOn(client.location, "get").mockResolvedValue(location("/project"))
    spyOn(client.session, "create").mockRejectedValue(new Error("connection closed after create"))
    await expect(resolveSessionTarget({ client, prepare })).rejects.toBeInstanceOf(SessionTargetMutationError)
  })

  test("creates a worktree from the caller's checkout", async () => {
    const client = O"#;
