//! Code-mode execution details and nested tool calls.

use std::sync::Arc;

use romacode_api::generated::{
    SessionMessageAssistantTool, SessionMessageAssistantToolState, ToolContent,
};
use romacode_ui::dialog::{DIALOG_INSET, DialogCx, FooterAction, FooterProps, footer};
use romacode_ui::tool_info::tool_display_metadata;
use romatui::syntax::SyntaxTheme;

use romacode_ui::locale::duration;
use romatui::input::strip_ansi_sequences;

use crate::prelude::*;

pub struct Live {
    part: RefCell<SessionMessageAssistantTool>,
    copied: Cell<Option<Copied>>,
    draw: RefCell<Option<Rc<dyn Fn()>>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Copied {
    Code,
    Output,
}

impl Live {
    pub fn set(&self, part: SessionMessageAssistantTool) {
        if *self.part.borrow() == part {
            return;
        }
        *self.part.borrow_mut() = part;
        self.redraw();
    }

    fn redraw(&self) {
        let draw = self.draw.borrow().clone();
        if let Some(draw) = draw {
            draw();
        }
    }
}

/// Opens the dialog for `part` in place of any open dialog. The handle lives while the dialog is open.
pub fn show(tui: &Tui, part: SessionMessageAssistantTool) -> Weak<Live> {
    let live = Rc::new(Live {
        part: RefCell::new(part),
        copied: Cell::new(None),
        draw: RefCell::default(),
    });
    let handle = Rc::downgrade(&live);
    let weak = tui.weak();
    let keep = live.clone();
    tui.dialogs.replace(
        move |cx| view(cx, weak.clone(), &live, cx.theme.page()),
        Some(Box::new(move || drop(keep))),
        DialogOptions::new(DialogSize::XLarge).key("execute"),
    );
    tui.dialogs.set_centered(true);
    handle
}

fn view(cx: &Rc<DialogCx>, tui: Weak<Tui>, live: &Rc<Live>, page: Theme) -> View {
    let app = &cx.app;
    let syntax = romacode_ui::code::syntax_theme(&page);
    let max_height = (u32::from(app.size().1) * 7 / 10).saturating_sub(6).max(3);

    let copy: Rc<dyn Fn(Copied)> = {
        let (tui, live) = (tui.clone(), Rc::downgrade(live));
        Rc::new(move |kind| {
            let (Some(tui), Some(live)) = (tui.upgrade(), live.upgrade()) else {
                return;
            };
            let shown = Shown::new(&live.part.borrow());
            let Some(text) = (match kind {
                Copied::Code => shown.code,
                Copied::Output => shown.text,
            }) else {
                return;
            };
            if !crate::features::selection::put(&tui.app, &text) {
                tui.toasts.error("Failed to copy to clipboard");
                return;
            }
            live.copied.set(Some(kind));
            // A footer action runs inside the footer it replaces, so the redraw waits.
            let live = Rc::downgrade(&live);
            tui.app.defer(bind!(live, |live, _| live.redraw()));
        })
    };

    let title = Text::new(app, "execute")
        .fg(cx.theme.text.base)
        .bold()
        .grow(1.0);
    let status = Text::new(app, "");
    let head = header(
        cx,
        HeaderProps {
            title_view: Some(
                View::new(app)
                    .row()
                    .gap(2)
                    .grow(1.0)
                    .child(&title)
                    .child(&status)
                    .as_any(),
            ),
            gap: Some(2),
            ..HeaderProps::default()
        },
    );
    let scroll = cx.scroll_box().scrollbars(false);
    let body = View::new(app)
        .bg(page.background.raised.high)
        .margin_edge(Edge::Left, -(DIALOG_INSET as i32))
        .margin_edge(Edge::Right, -(DIALOG_INSET as i32))
        .child(&scroll);
    let foot = View::new(app);

    let draw: Rc<dyn Fn()> = {
        let (cx, live) = (Rc::downgrade(cx), Rc::downgrade(live));
        let (status, scroll, foot, copy) =
            (status.clone(), scroll.clone(), foot.clone(), copy.clone());
        Rc::new(move || {
            let (Some(cx), Some(live)) = (cx.upgrade(), live.upgrade()) else {
                return;
            };
            let shown = Shown::new(&live.part.borrow());
            status.set_text(shown.status.clone());
            status.fg(if shown.failed {
                cx.theme.text.feedback.error.base
            } else {
                cx.theme.text.muted
            });
            let width = cx
                .dialogs
                .size()
                .width()
                .min(u32::from(cx.width()).saturating_sub(2))
                .saturating_sub(2 * DIALOG_INSET)
                .max(20) as usize;
            scroll.height(shown.height(width).min(max_height as usize) as u32);
            scroll.content_view().clear();
            scroll
                .content_view()
                .add(&content(&cx.app, &page, &syntax, &shown, width));
            foot.clear();
            foot.add(&footer(
                &cx,
                FooterProps {
                    primary: [
                        (Copied::Code, "copy code", "c"),
                        (Copied::Output, "copy output", "o"),
                    ]
                    .into_iter()
                    .map(|(kind, title, key)| {
                        let mut action = if live.copied.get() == Some(kind) {
                            let mut action = FooterAction::new("✓ copied");
                            action.color = Some(cx.theme.text.feedback.success.base);
                            action
                        } else {
                            FooterAction::new(title).key(key)
                        };
                        let copy = copy.clone();
                        action.on_trigger = Some(Rc::new(move || copy(kind)));
                        action
                    })
                    .collect(),
                    ..FooterProps::default()
                },
            ));
        })
    };
    *live.draw.borrow_mut() = Some(draw.clone());
    draw();
    cx.keep_scroll(&scroll);

    let scroll_by = |rows: f64| {
        let scroll = scroll.clone();
        move |_: Option<&str>, _: Option<&KeyEvent>| {
            scroll.scroll_by(0.0, rows);
        }
    };
    let copy_command = |kind: Copied| {
        let copy = copy.clone();
        move |_: Option<&str>, _: Option<&KeyEvent>| copy(kind)
    };
    let (top, bottom) = (scroll.clone(), scroll.clone());
    let page_rows = f64::from(max_height);
    cx.layer(KeymapLayer::new(vec![
        TuiCommand::inline("up", scroll_by(-1.0))
            .title("Scroll up")
            .group("Execute"),
        TuiCommand::inline("down", scroll_by(1.0))
            .title("Scroll down")
            .group("Execute"),
        TuiCommand::inline("pageup", scroll_by(-page_rows))
            .title("Previous page")
            .group("Execute"),
        TuiCommand::inline("pagedown", scroll_by(page_rows))
            .title("Next page")
            .group("Execute"),
        TuiCommand::inline("home", move |_, _| {
            top.scroll_to(0.0, 0.0);
        })
        .title("Scroll to code")
        .group("Execute"),
        TuiCommand::inline("end", move |_, _| {
            bottom.scroll_to(0.0, f64::MAX);
        })
        .title("Scroll to output")
        .group("Execute"),
        TuiCommand::inline("c", copy_command(Copied::Code))
            .title("Copy code")
            .group("Execute"),
        TuiCommand::inline("o", copy_command(Copied::Output))
            .title("Copy output")
            .group("Execute"),
    ]));

    romacode_ui::dialog::layout_view(cx, &head, &body, Some(&foot), DIALOG_INSET, 0)
}

struct Shown {
    code: Option<String>,
    text: Option<String>,
    /// The output split into its JSON result and the warnings and logs after it.
    highlighted: Option<(String, Option<String>)>,
    failed: bool,
    completed: bool,
    status: String,
}

impl Shown {
    fn new(part: &SessionMessageAssistantTool) -> Self {
        let state = &part.state;
        let input = serde_json::to_value(state).unwrap_or_default();
        let code = input
            .get("input")
            .and_then(|input| input.get("code"))
            .and_then(Value::as_str)
            .filter(|code| !code.is_empty())
            .map(str::to_owned);
        let text = match state {
            SessionMessageAssistantToolState::Error(state) => {
                Some(strip_ansi_sequences(&state.error.message)).filter(|text| !text.is_empty())
            }
            SessionMessageAssistantToolState::Completed(state) => Some(strip_ansi_sequences(
                state
                    .content
                    .iter()
                    .filter_map(|item| match item {
                        ToolContent::Text(text) => Some(text.text.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
                    .trim(),
            ))
            .filter(|text| !text.is_empty()),
            _ => None,
        };
        let failed = match state {
            SessionMessageAssistantToolState::Error(_) => true,
            SessionMessageAssistantToolState::Streaming(_) => false,
            state => tool_display_metadata(state).get("error") == Some(&Value::Bool(true)),
        };
        let took = part
            .time
            .completed
            .filter(|completed| *completed != 0.0)
            .map(|completed| {
                format!(
                    " · {}",
                    duration(completed - part.time.ran.unwrap_or(part.time.created))
                )
            })
            .unwrap_or_default();
        let status = match state {
            SessionMessageAssistantToolState::Streaming(_) => "Receiving code…".to_owned(),
            SessionMessageAssistantToolState::Running(_) => "Running".to_owned(),
            _ if failed => format!("Failed{took}"),
            _ => format!("Completed{took}"),
        };
        Self {
            highlighted: text.as_deref().and_then(highlighted),
            code,
            text,
            failed,
            completed: matches!(state, SessionMessageAssistantToolState::Completed(_)),
            status,
        }
    }

    fn digits(&self) -> usize {
        let lines = |text: Option<&str>| text.map_or(0, |text| text.split('\n').count());
        lines(self.code.as_deref())
            .max(lines(
                self.highlighted.as_ref().map(|(json, _)| json.as_str()),
            ))
            .max(1)
            .to_string()
            .len()
    }

    /// The scroll box's height before the dialog's cap: code and JSON wrap by character, so it is known.
    fn height(&self, width: usize) -> usize {
        let code_width = width.saturating_sub(self.digits() + 1).max(1);
        let output = match &self.highlighted {
            Some((json, rest)) => {
                char_wrapped_rows(Some(json), code_width) + word_wrapped_rows(rest.as_deref(), code_width)
            }
            None => word_wrapped_rows(self.text.as_deref(), width).max(1),
        };
        char_wrapped_rows(self.code.as_deref(), code_width).max(1) + output + 5
    }
}

fn content(
    app: &App,
    theme: &Theme,
    syntax: &Arc<SyntaxTheme>,
    shown: &Shown,
    width: usize,
) -> View {
    let digits = shown.digits();
    let code_width = width.saturating_sub(digits + 1).max(1);
    let heading = |label: &str| Text::new(app, label).fg(theme.text.muted).bold();
    let code = View::new(app).column().child(&heading("Code"));
    match &shown.code {
        Some(value) => code.add(&guttered(
            app,
            theme,
            syntax,
            value,
            "typescript",
            digits,
            code_width,
        )),
        None => code.add(&Text::new(app, "Waiting for code…").fg(theme.text.muted)),
    };
    let output = View::new(app).column().child(&heading("Output"));
    let text_fg = if shown.failed {
        theme.text.feedback.error.base
    } else {
        theme.text.base
    };
    match &shown.highlighted {
        Some((json, rest)) => {
            output.add(&guttered(
                app, theme, syntax, json, "json", digits, code_width,
            ));
            if let Some(rest) = rest {
                output.add(
                    &View::new(app)
                        .padding_edge(Edge::Left, (digits + 1) as u32)
                        .child(
                            &Text::new(app, rest.clone())
                                .fg(text_fg)
                                .wrap(WrapMode::Word),
                        ),
                );
            }
        }
        None => {
            let (text, fg) = match &shown.text {
                Some(text) => (text.clone(), text_fg),
                None if shown.completed => ("No output".to_owned(), theme.text.muted),
                None => ("Waiting for output…".to_owned(), theme.text.muted),
            };
            output.add(&Text::new(app, text).fg(fg).wrap(WrapMode::Word));
        }
    }
    View::new(app)
        .column()
        .gap(1)
        .padding_x(DIALOG_INSET)
        .padding_y(1)
        .child(&code)
        .child(&output)
}

/// `GutteredCode`: highlighted code, wrapped by character, after one left-aligned gutter of line numbers
/// that leaves continuation rows unnumbered.
fn guttered(
    app: &App,
    theme: &Theme,
    syntax: &Arc<SyntaxTheme>,
    content: &str,
    filetype: &str,
    digits: usize,
    width: usize,
) -> View {
    let gutter = content
        .split('\n')
        .enumerate()
        .flat_map(|(index, line)| {
            let rows = line_char_rows(line, width);
            std::iter::once(format!("{:<digits$}", index + 1))
                .chain(std::iter::repeat_n(" ".repeat(digits), rows - 1))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let code = romacode_ui::code::view(app, theme, syntax, Some(filetype), content)
        .wrap(WrapMode::Char)
        .grow(1.0)
        .shrink(1.0)
        .min_width(0);
    View::new(app)
        .row()
        .gap(1)
        .width(Length::Percent(100.0))
        .child(
            &Text::new(app, gutter)
                .fg(theme.text.muted)
                .shrink(0.0)
                .width(digits as u32),
        )
        .child(&code)
}

/// `highlightedOutput` (`formatExecuteOutput`): a JSON result, indented because code mode returns it compact,
/// optionally followed by `Warnings:` and `Logs:` sections.
fn highlighted(text: &str) -> Option<(String, Option<String>)> {
    if !text.starts_with('{') && !text.starts_with('[') {
        return None;
    }
    let end = ["\n\nWarnings:\n", "\n\nLogs:\n"]
        .iter()
        .filter_map(|marker| text.find(marker))
        .min()
        .unwrap_or(text.len());
    let json = serde_json::from_str::<Value>(&text[..end]).ok()?;
    let rest = text[end..].trim();
    Some((
        romacode_local::jsonc::stringify_pretty(&json),
        (!rest.is_empty()).then(|| rest.to_owned()),
    ))
}

const TAB_STOP: usize = 4;

fn char_cells(ch: char, col: usize) -> usize {
    if ch == '\t' {
        return TAB_STOP - (col % TAB_STOP);
    }
    unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0)
}

/// Greedy character wrapping measured in terminal display cells (not bytes or scalar count).
/// Returns `(rows, occupied_columns_on_last_row)`.
fn char_wrap_state(line: &str, width: usize) -> (usize, usize) {
    let width = width.max(1);
    let mut rows = 1usize;
    let mut col = 0usize;
    for ch in line.chars() {
        let mut cells = char_cells(ch, col);
        if cells == 0 {
            continue;
        }
        if col > 0 && col + cells > width {
            rows += 1;
            col = 0;
            cells = char_cells(ch, col);
        }
        col += cells;
    }
    (rows, col)
}

fn line_char_rows(line: &str, width: usize) -> usize {
    char_wrap_state(line, width).0
}

fn line_word_rows(line: &str, width: usize) -> usize {
    let width = width.max(1);
    let mut rows = 1usize;
    let mut col = 0usize;
    for word in line.split_whitespace() {
        let (word_rows, last_col) = char_wrap_state(word, width);
        let word_width: usize = word
            .chars()
            .map(|ch| unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0))
            .sum();
        if word_rows == 1 {
            if col == 0 {
                col = last_col;
            } else if col + 1 + word_width <= width {
                col += 1 + word_width;
            } else {
                rows += 1;
                col = last_col;
            }
        } else {
            if col > 0 {
                rows += 1;
            }
            rows += word_rows - 1;
            col = last_col;
        }
    }
    rows
}

fn char_wrapped_rows(text: Option<&str>, width: usize) -> usize {
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return 0;
    };
    text.split('\n').map(|line| line_char_rows(line, width)).sum()
}

fn word_wrapped_rows(text: Option<&str>, width: usize) -> usize {
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return 0;
    };
    text.split('\n').map(|line| line_word_rows(line, width)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_wrap_counts_display_cells_for_wide_text() {
        assert_eq!(line_char_rows("中文中文", 4), 2);
        assert_eq!(line_char_rows("a中b", 3), 2);
        assert_eq!(line_char_rows("abcd", 4), 1);
        assert_eq!(line_char_rows("abcde", 4), 2);
        assert_eq!(line_char_rows("", 4), 1);
    }

    #[test]
    fn word_wrap_counts_word_boundaries_not_just_character_ceilings() {
        assert_eq!(word_wrapped_rows(Some("aaaaaa bbbbbb cccccc dddddd"), 10), 4);
        assert_eq!(char_wrapped_rows(Some("aaaaaa bbbbbb cccccc dddddd"), 10), 3);
        assert_eq!(word_wrapped_rows(None, 10), 0);
    }
}
