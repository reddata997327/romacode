//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/session-tabs-model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionTab {
    pub sessionID: String,
    pub title: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SessionTabUnread {
    Activity,
    Error,
}
impl SessionTabUnread {
    pub fn as_str(&self) -> &'static str {
        match self {
            SessionTabUnread::Activity => "activity",
            SessionTabUnread::Error => "error",
        }
    }
}
pub const NEW_SESSION_TAB_TITLE: &str = "New session";
pub fn sessionTabNumberLabel(_index: f64) {
    // return String(index + 1)
}
pub fn sessionTabDetail(_project: String, _current: String, _defaultBranch: String, _worktree: bool) {
    // const branch = worktree && current !== defaultBranch ? current : undefined
    //   return branch && project ? `${project} ⎇ ${branch}` : (branch ?? project)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionTabHistory {
    pub entries: Vec<String /* readonly string */>,
    pub index: f64,
}
pub fn sessionTabComplete(_unread: SessionTabUnread, _busy: bool) {
    // return unread === "activity" && !busy
}
pub const SESSION_TAB_WIDTH: i64 = 22;
pub const SESSION_TAB_MAX_WIDTH: i64 = 32;
pub const SESSION_TAB_MIN_WIDTH: i64 = 8;
pub const sessionTabOverflowWidth_SOURCE: &str = r#"(count: number) => String(count).length + 2"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns SessionTab[]).
pub fn openSessionTab(_tabs: Vec<SessionTab>, _tab: SessionTab) {
    // const index = tabs.findIndex((item) => item.sessionID === tab.sessionID)
    //   if (index === -1) return [...tabs, tab]
    //   if (!tab.title || tabs[index]?.title === tab.title) return tabs
    //   return tabs.map((item, position) => (position === index ? { ...item, title: tab.title } : item))
}
pub fn closeSessionTab(_tabs: Vec<SessionTab>, _sessionID: String, _lastIndex: f64) {
    // const index = tabs.findIndex((tab) => tab.sessionID === sessionID)
    //   // Like openSessionTab and moveSessionTab, a no-op returns the same reference so callers can
    //   // detect it by identity. Another TUI sharing the tab list may already have closed the tab, so
    //   // its last known index still picks the neighbour that took its place.
    //   if (index === -1)
    //     return { tabs, next: lastIndex === undefined ? undefined : tabs[Math.min(lastIndex, tabs.length - 1)]?.sessionID }
    //   return {
    //     tabs: tabs.filter((tab) => tab.sessionID !== sessionID),
    //     next: tabs[index + 1]?.sessionID ?? tabs[index - 1]?.sessionID,
    //   }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClosedSessionTab {
    pub tab: SessionTab,
    pub index: f64,
}
// Original TypeScript signature (returns ClosedSessionTab[]).
pub fn recordClosedSessionTab(_stack: Vec<String /* readonly ClosedSessionTab */>, _tab: SessionTab, _index: f64) {
    // return [...stack.filter((entry) => entry.tab.sessionID !== tab.sessionID), { tab, index }].slice(
    //     -CLOSED_SESSION_TAB_LIMIT,
    //   )
}
pub fn reopenSessionTab(_stack: Vec<String /* readonly ClosedSessionTab */>, _tabs: Vec<String /* readonly SessionTab */>, _sessionID: String) {
    // const remaining = [...stack]
    //   while (remaining.length > 0) {
    //     const index = sessionID ? remaining.findIndex((entry) => entry.tab.sessionID === sessionID) : remaining.length - 1
    //     if (index === -1) break
    //     const [entry] = remaining.splice(index, 1)
    //     if (tabs.some((tab) => tab.sessionID === entry.tab.sessionID)) continue
    //     const next = [...tabs]
    //     next.splice(Math.min(entry.index, tabs.length), 0, entry.tab)
    //     return { stack: remaining, tabs: next, sessionID: entry.tab.sessionID }
    //   }
    //   return { stack: remaining, tabs: undefined, sessionID: undefined }
}
// Original TypeScript signature (returns SessionTab[]).
pub fn moveSessionTab(_tabs: Vec<SessionTab>, _sessionID: String, _index: f64) {
    // const from = tabs.findIndex((tab) => tab.sessionID === sessionID)
    //   const to = Math.max(0, Math.min(tabs.length - 1, index))
    //   if (from === -1 || from === to) return tabs
    //   const next = tabs.filter((tab) => tab.sessionID !== sessionID)
    //   next.splice(to, 0, tabs[from])
    //   return next
}
pub fn cycleSessionTab(_tabs: Vec<String /* readonly SessionTab */>, _active: String, _direction: String /* 1 | -1 */, _matches: String /* (tab: SessionTab) => boolean = () => true */) {
    // if (tabs.length === 0) return
    //   const index = tabs.findIndex((tab) => tab.sessionID === active)
    //   const start = index === -1 ? (direction === 1 ? -1 : 0) : index
    //   return Array.from(
    //     { length: tabs.length },
    //     (_, offset) => tabs[(start + direction * (offset + 1) + tabs.length * 2) % tabs.length],
    //   ).find(matches)
}
// Original TypeScript signature (returns SessionTabHistory).
pub fn recordSessionTabHistory(_history: SessionTabHistory, _sessionID: String) {
    // if (history.entries[history.index] === sessionID) return history
    //   const entries = [...history.entries.slice(0, history.index + 1), sessionID].slice(-SESSION_TAB_HISTORY_LIMIT)
    //   return { entries, index: entries.length - 1 }
}
pub fn moveSessionTabHistory(_history: SessionTabHistory, _tabs: Vec<String /* readonly SessionTab */>, _active: String, _direction: String /* 1 | -1 */) {
    // if (!active) {
    //     const sessionID = history.entries[history.index]
    //     return tabs.some((tab) => tab.sessionID === sessionID) ? { history, sessionID } : { history, sessionID: undefined }
    //   }
    //   const entries = history.entries.map((sessionID, index) => ({ sessionID, index }))
    //   const candidates = direction === -1 ? entries.slice(0, history.index).reverse() : entries.slice(history.index + 1)
    //   const target = candidates.find(
    //     (entry) => entry.sessionID !== active && tabs.some((tab) => tab.sessionID === entry.sessionID),
    //   )
    //   if (!target) return { history, sessionID: undefined }
    //   return { history: { ...history, index: target.index }, sessionID: target.sessionID }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionTabMotionValues {
    pub widths: Vec<f64>,
    pub selections: Vec<f64>,
    pub activities: Vec<f64>,
}
// Original TypeScript signature (returns SessionTabMotionValues | undefined).
pub fn seedSessionTabMotion(_previous: Vec<String /* readonly string */>, _ids: Vec<String /* readonly string */>, _current: SessionTabMotionValues, _next: SessionTabMotionValues) {
    // const positions = ids.map((id) => previous.indexOf(id))
    //   if (positions.every((position) => position === -1)) return undefined
    //   return {
    //     widths: positions.map((position, index) =>
    //       position === -1 ? 0 : (current.widths[position] ?? next.widths[index] ?? 0),
    //     ),
    //     selections: positions.map(
    //       (position, index) => (position === -1 ? next.selections[index] : current.selections[position]) ?? 0,
    //     ),
    //     activities: positions.map(
    //       (position, index) => (position === -1 ? next.activities[index] : current.activities[position]) ?? 0,
    //     ),
    //   }
}
pub fn adaptiveSessionTabLayout(_tabs: Vec<String /* readonly SessionTab */>, _active: String, _available: f64, _previousStart___0: String) {
    // if (tabs.length === 0) return { tabs: [], widths: [], before: 0, after: 0, start: 0, total: 0 }
    //
    //   const activeIndex = tabs.findIndex((tab) => tab.sessionID === active)
    //   const fit = (width: number) =>
    //     Math.min(
    //       tabs.length,
    //       Math.max(
    //         1,
    //         activeIndex === -1
    //           ? Math.floor(Math.max(0, width) / SESSION_TAB_MIN_WIDTH)
    //           : 1 + Math.floor((Math.max(0, width) - SESSION_TAB_WIDTH) / SESSION_TAB_MIN_WIDTH),
    //       ),
    //     )
    //   const solve = (count: number, start: number, attempts: number): { count: number; start: number } => {
    //     const boundedStart = Math.min(Math.max(0, start), tabs.length - count)
    //     const nextStart = Math.min(
    //       Math.max(
    //         0,
    //         activeIndex === -1
    //           ? boundedStart
    //           : activeIndex < boundedStart
    //             ? activeIndex
    //             : activeIndex >= boundedStart + count
    //               ? activeIndex - count + 1
    //               : boundedStart,
    //       ),
    //       tabs.length - count,
    //     )
    //     const markers =
    //       (nextStart > 0 ? sessionTabOverflowWidth(nextStart) : 0) +
    //       (nextStart + count < tabs.length ? sessionTabOverflowWidth(tabs.length - nextStart - count) : 0)
    //     const nextCount = fit(available - markers)
    //     if (nextCount === count || attempts === 0) return { count, start: nextStart }
    //     return solve(nextCount, nextStart, attempts - 1)
    //   }
    //   const solved = solve(fit(available), previousStart, 3)
    //   const visible = tabs.slice(solved.start, solved.start + solved.count)
    //   const before = solved.start
    //   const after = tabs.length - solved.start - solved.count
    //   const contentWidth = Math.max(
    //     1,
    //     available - (before > 0 ? sessionTabOverflowWidth(before) : 0) - (after > 0 ? sessionTabOverflowWidth(after) : 0),
    //   )
    //   const roomy = contentWidth >= SESSION_TAB_WIDTH * visible.length
    //   const total = roomy ? Math.min(contentWidth, SESSION_TAB_MAX_WIDTH * visible.length) : contentWidth
    //   if (roomy || activeIndex === -1) {
    //     const width = Math.floor(total / visible.length)
    //     const remainder = total - width * visible.length
    //     return {
    //       tabs: visible,
    //       widths: visible.map((_, index) => width + Number(index < remainder)),
    //       before,
    //       after,
    //       start: solved.start,
    //       total,
    //     }
    //   }
    //   const inactiveWidth =
    //     visible.length === 1
    //       ? 0
    // // ... (truncated 17 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Overflow markers reserve one gap cell beside the arrow and count, e.g. "‹12 " and " 12›".




const CLOSED_SESSION_TAB_LIMIT = 25



/**
 * Pop the most recently closed tab that is not already open and restore it at its original
 * position. Entries for already-open sessions are consumed so repeated reopens walk the stack.
 * Selecting a session removes only its entry, preserving the rest of the closed history.
 */






// In-memory navigation history is bounded so a long-lived TUI does not accumulate one entry per
// session switch forever; the oldest entries fall off first.
const SESSION_TAB_HISTORY_LIMIT = 100





/**
 * Seed width motion for a visible-tab membership change: retained tabs keep their current animated
 * values and first-seen tabs grow in from zero width. Returns undefined when nothing is retained,
 * meaning the window was fully replaced and the strip should jump.
 */"#;
