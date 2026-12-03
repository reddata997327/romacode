//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/context/session-tabs-model.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("session tabs", () => {
  test("appends the branch to the project detail", () => {
    expect(sessionTabDetail("romacode", "feature/sidebar", "main", true)).toBe("romacode ⎇ feature/sidebar")
    expect(sessionTabDetail("romacode", "feature/sidebar", undefined, true)).toBe("romacode ⎇ feature/sidebar")
    expect(sessionTabDetail("romacode", "feature/sidebar", "main", false)).toBe("romacode")
    expect(sessionTabDetail("romacode", "main", "main", true)).toBe("romacode")
    expect(sessionTabDetail("romacode", undefined, "main", true)).toBe("romacode")
  })

  test("labels tabs by ordinal", () => {
    expect(Array.from({ length: 12 }, (_, index) => sessionTabNumberLabel(index))).toEqual([
      "1",
      "2",
      "3",
      "4",
      "5",
      "6",
      "7",
      "8",
      "9",
      "10",
      "11",
      "12",
    ])
  })

  test("moves a tab to a clamped index and returns the same tabs for no-ops", () => {
    const tabs = ["a", "b", "c"].map((sessionID) => ({ sessionID }))
    expect(moveSessionTab(tabs, "a", 2).map((tab) => tab.sessionID)).toEqual(["b", "c", "a"])
    expect(moveSessionTab(tabs, "c", -5).map((tab) => tab.sessionID)).toEqual(["c", "a", "b"])
    expect(moveSessionTab(tabs, "b", 99).map((tab) => tab.sessionID)).toEqual(["a", "c", "b"])
    expect(moveSessionTab(tabs, "b", 1)).toBe(tabs)
    expect(moveSessionTab(tabs, "missing", 0)).toBe(tabs)
  })

  test("open seeding keeps survivors and grows the new tab from zero", () => {
    const seeded = seedSessionTabMotion(
      ["a", "b"],
      ["a", "b", "c"],
      { widths: [35, 35], selections: [1, 0], activities: [0, 1] },
      { widths: [24, 23, 23], selections: [1, 0, 0], activities: [0, 1, 0] },
    )
    expect(seeded).toEqual({ widths: [35, 35, 0], selections: [1, 0, 0], activities: [0, 1, 0] })
  })

  test("close seeding keeps survivors at their current animated widths", () => {
    const seeded = seedSessionTabMotion(
      ["a", "b", "c"],
      ["a", "c"],
      { widths: [24, 23, 23], selections: [1, 0, 0], activities: [0, 0, 1] },
      { widths: [35, 35], selections: [1, 0], activities: [0, 1] },
    )
    expect(seeded).toEqual({ widths: [24, 23], selections: [1, 0], activities: [0, 1] })
  })

  test("window shifts keep retained tabs and grow revealed ones", () => {
    const seeded = seedSessionTabMotion(
      ["a", "b", "c"],
      ["b", "c", "d"],
      { widths: [22, 8, 8], selections: [1, 0, 0], activities: [0, 0, 0] },
      { widths: [8, 8, 22], selections: [0, 0, 1], activities: [0, 0, 0] },
    )
    expect(seeded).toEqual({ widths: [8, 8, 0], selections: [0, 0, 1], activities: [0, 0, 0] })
  })

  test("fully replaced windows jump instead of seeding", () => {
    const values = { widths: [22], selections: [1], activities: [0] }
    expect(seedSessionTabMotion(["a"], ["z"], values, values)).toBeUndefined()
  })

  test("overflow markers reserve room for a gap beside their digits", () => {
    expect(sessionTabOverflowWidth(5)).toBe(3)
    expect(sessionTabOverflowWidth(12)).toBe(4)
  })

  test("opens each session once and refreshes its title", () => {
    const tabs = openSessionTab([{ sessionID: "a", title: "Old" }], { sessionID: "a", title: "New" })
    expect(tabs).toEqual([{ sessionID: "a", title: "New" }])
    expect(openSessionTab(tabs, { sessionID: "b" })).toEqual([{ sessionID: "a", title: "New" }, { sessionID: "b" }])
    expect(openSessionTab(tabs, { sessionID: "a", title: "New" })).toBe(tabs)
  })

  test("selects the right tab then the left tab after closing", () => {
    expect(closeSessionTab([{ sessionID: "a" }, { sessionID: "b" }, { sessionID: "c" }], "b")).toEqual({
      tabs: [{ sessionID: "a" }, { sessionID: "c" }],
      next: "c",
    })
    expect(closeSessionTab([{ sessionID: "a" }, { sessionID: "b" }], "b").next).toBe("a")
    expect(closeSessionTab([{ sessionID: "a" }], "a").next).toBeUndefined()
  })

  test("closing an unknown session returns the same tabs reference", () => {
    const tabs = [{ sessionID: "a" }, { sessionID: "b" }]
    expect(closeSessionTab(tabs, "missing").tabs).toBe(tabs)
  })

  test("closing an already removed tab picks the neighbour at its last index", () => {
    const tabs = [{ sessionID: "a" }, { sessionID: "c" }]
    expect(closeSessionTab(tabs, "b", 1)).toEqual({ tabs, next: "c" })
    expect(closeSessionTab(tabs, "d", 2).next).toBe("c")
    expect(closeSessionTab(tabs, "b").next).toBeUndefined()
    expect(closeSessionTab([], "b", 0).next).toBeUndefined()
  })

  test("cycles through a filtered tab set in either direction", () => {
    const tabs = ["a", "c", "e"].map((sessionID) => ({ sessionID }))
    expect(cycleSessionTab(tabs, "c", 1)?.sessionID).toBe("e")
    expect(cycleSessionTab(tabs, "c", -1)?.sessionID).toBe("a")
    expect(cycleSessionTab(tabs, "e", 1)?.sessionID).toBe("a")
    expect(cycleSessionTab(tabs, "b", 1)?.sessionID).toBe("a")
  })

  test("cycles to the nearest matching tab from an unmatched active tab", () => {
    const tabs = ["a", "b", "c", "d", "e"].map((sessionID) => ({ sessionID }))
    const unread = new Set(["a", "d"])
    const matches = (tab: { sessionID: string }) => unread.has(tab.sessionID)

    expect(cycleSessionTab(tabs, "c", 1, matches)?.sessionID).toBe("d")
    expect(cycleSessionTab(tabs, "c", -1, matches)?.sessionID).toBe("a")
    expect(cycleSessionTab(tabs, "e", 1, matches)?.sessionID).toBe("a")
    expect(cycleSessionTab(tabs, "a", -1, matches)?.sessionID).toBe("d")
  })

  test("moves backward and forward through selection history", () => {
    const tabs = ["a", "b", "c", "d"].map((sessionID) => ({ sessionID }))
    const history = ["a", "b", "c", "d"].reduce(recordSessionTabHistory, { entries: [], index: -1 })
    const backToC = moveSessionTabHistory(history, tabs, "d", -1)
    const backToB = moveSessionTabHistory(backToC.history, tabs, "c", -1)
    const forwardToC = moveSessionTabHistory(backToB.history, tabs, "b", 1)
    const forwardToD = moveSessionTabHistory(f"#;
