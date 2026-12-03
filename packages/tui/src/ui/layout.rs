//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/layout.ts`.
//!
//! Layout constants and clamps, ported 1:1.
//!
// Original imports (mapped to crate modules):
//   (none - pure functions and constants)

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SESSION_SIDEBAR_WIDTH: usize = 42;
pub const SESSION_TABS_COMPACT_WIDTH: usize = 5;
pub const SESSION_TABS_COMPACT_BREAKPOINT: usize = 12;
pub const SESSION_SIDEBAR_MAX_WIDTH: usize = 72;
const SESSION_CONTENT_MIN_WIDTH: usize = 44;
const SESSION_CONTENT_PREFERRED_WIDTH: usize = 64;

/// Like vertical tabs, a docked panel fits when the session keeps its
/// preferred width beside a minimum-width pane. Narrower, panels take over
/// the screen.
pub const SESSION_PANEL_SPLIT_MIN_WIDTH: usize =
    SESSION_CONTENT_PREFERRED_WIDTH + SESSION_CONTENT_MIN_WIDTH;

pub fn sessionTabsFitVertically(total: usize, width: usize) -> bool {
    session_tabs_fit_vertically(total, width)
}

pub fn session_tabs_fit_vertically(total: usize, width: usize) -> bool {
    total >= width + SESSION_CONTENT_PREFERRED_WIDTH
}

pub fn clampSessionTabsWidth(width: usize, total: usize) -> usize {
    clamp_session_tabs_width(width, total)
}

pub fn clamp_session_tabs_width(width: usize, total: usize) -> usize {
    SESSION_TABS_COMPACT_WIDTH.max(
        width
            .min(SESSION_SIDEBAR_MAX_WIDTH)
            .min(total.saturating_sub(SESSION_CONTENT_MIN_WIDTH)),
    )
}

pub fn clampSessionPaneWidth(width: usize, total: usize) -> usize {
    clamp_session_pane_width(width, total)
}

pub fn clamp_session_pane_width(width: usize, total: usize) -> usize {
    let half = (total / 2).max(1);
    // Preserve the equal split when there is not enough room for both pane minima.
    let floor = half.min(24);
    let ceiling = half.max(total.saturating_sub(SESSION_CONTENT_MIN_WIDTH));
    floor.max(width.min(ceiling))
}
