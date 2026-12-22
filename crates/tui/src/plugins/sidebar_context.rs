//! Sidebar context meter and cost for the session family - the FIRST section of the side
//! panel. The meter is server-authoritative: the same projected `used / window` number the
//! compaction trigger measures, published with the step events, so the display can never
//! disagree with the trigger. The section reads `Context`, the grouped token count
//! (`4,786 tokens`) and the fill (`2% used`); the prompt footer shows the same meter compactly
//! (`4.8K (2%)`). Auto-compactions and spend appear below only once there are any.

use std::cell::RefCell;

use romacode_api::generated::ModelInfo;
use romacode_plugin::abi::v2::{Node, Place, Surface};
use romacode_plugin::abi::{self, Changed, Placement, Span};
use romacode_plugin::slot;

use super::{hidden, kept};

pub fn plugin() -> abi::Plugin {
    abi::Plugin {
        id: "romacode.sidebar.context",
        setup,
    }
}

const ROOT: &str = "context";

fn setup(setup: &mut abi::Setup) -> Result<(), String> {
    let last: RefCell<Option<Last>> = RefCell::default();
    let surface = Surface::new(
        "context",
        // prepended: the context block sits at the top of the side panel, above every
        // other sidebar section
        Place::Slot(Placement::prepend(slot::SIDEBAR_CONTENT)),
        move |cx| {
            let Some(session) = cx
                .input
                .slot
                .as_ref()
                .and_then(|slot| slot.session_id.as_deref())
            else {
                return hidden(ROOT);
            };
            let changed = &cx.input.changed;
            let mut last = last.borrow_mut();
            let fresh = changed.all || last.as_ref().is_none_or(|last| last.session != session);
            let last = match &mut *last {
                Some(last) if !fresh => last,
                last => last.insert(Last::new(session)),
            };
            let model = last.update(cx.read, changed, fresh);
            if !fresh && last.shown == Some(model) {
                return kept(ROOT);
            }
            last.shown = Some(model);
            model.map_or_else(|| hidden(ROOT), |model| view(&model).with_id(ROOT))
        },
    );
    setup.surface(surface);
    Ok(())
}

pub type Model = Option<(Option<Meter>, f64)>;

/// How full the window may get before the meter changes its tone: a compaction is close.
pub const NEAR_AT: f64 = 0.9;

/// Where the meter stands against the window. A compaction drops `used` back down, so there
/// are no ready/writing bands to wait through any more - the number just sawtooths at the
/// compaction boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Band {
    #[default]
    Normal,
    /// 90%: the next auto-compaction is close.
    Near,
}

impl Band {
    pub fn of(ratio: f64) -> Self {
        if ratio >= NEAR_AT {
            Self::Near
        } else {
            Self::Normal
        }
    }

    /// The theme color of the meter in this band.
    pub fn color(self) -> &'static str {
        match self {
            Self::Normal => "text.muted",
            Self::Near => "text.feedback.warning.base",
        }
    }
}

/// The server-published meter of the session's last step: the projected size of the next
/// request against the model's resolved window, the context generation, the tokens the
/// session consumed so far, and the auto-compactions it went through.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Meter {
    pub used: f64,
    pub window: f64,
    pub generation: u64,
    pub consumed: f64,
    pub compactions: u64,
}

impl Meter {
    /// The tokens in the window, grouped by thousands, e.g. `4,786 tokens` (the sidebar's first line).
    pub fn tokens(&self) -> String {
        format!("{} tokens", grouped(self.used))
    }

    /// How full the window is, as a whole percentage. `None` without a resolved window, where a
    /// fill has no meaning.
    pub fn percent(&self) -> Option<u64> {
        (self.window > 0.0 && self.used.is_finite())
            .then(|| (self.used.max(0.0) / self.window * 100.0).round() as u64)
    }

    /// The sidebar's second line, e.g. `2% used`.
    pub fn used_line(&self) -> Option<String> {
        self.percent().map(|percent| format!("{percent}% used"))
    }

    /// The compact reading the prompt footer shows, e.g. `4.8K (2%)`. Without a resolved window
    /// only the used reading shows.
    pub fn compact(&self) -> String {
        let used = abbrev(self.used).replace('k', "K");
        match self.percent() {
            Some(percent) => format!("{used} ({percent}%)"),
            None => used,
        }
    }

    pub fn band(&self) -> Band {
        if self.window > 0.0 {
            Band::of(self.used / self.window)
        } else {
            Band::Normal
        }
    }
}

/// What the section last read for its session. It reads the meter when the session's status or
/// messages changed, and its family when a location changed.
#[derive(Default)]
pub struct Last {
    session: String,
    location: Option<abi::LocationRef>,
    models: Option<std::sync::Arc<[ModelInfo]>>,
    models_location: Option<abi::LocationRef>,
    meter: Option<Meter>,
    /// The meter the session record held at the last read, so an unchanged meter does not repaint.
    pub generation: u64,
    cost: f64,
    /// The IDs of the session's family at the last cost read.
    family: Vec<String>,
    /// Subagents that run or own running background jobs.
    pub running: usize,
    pub shells: usize,
    /// Code Mode scripts the session runs in the background.
    pub scripts: usize,
    pub shown: Option<Model>,
}

impl Last {
    pub fn new(session: &str) -> Self {
        Self {
            session: session.to_owned(),
            ..Self::default()
        }
    }

    pub fn session(&self) -> &str {
        &self.session
    }

    pub fn update(&mut self, read: &dyn abi::Read, changed: &Changed, fresh: bool) -> Model {
        let info = fresh || changed.session(&self.session);
        if info {
            let session = read.session(&self.session).map(|session| session.info);
            self.location = session.as_ref().map(|info| abi::LocationRef {
                directory: info.location.directory.0.clone(),
                workspace: None,
            });
        }
        let family = |id: &String| *id == self.session || self.family.contains(id);
        if fresh
            || !changed.locations.is_empty()
            || changed.sessions.iter().any(|id| {
                family(id)
                    || read
                        .session(id)
                        .and_then(|session| session.info.parent_id)
                        .is_some_and(|parent| family(&parent.0))
            })
        {
            let family = read.family(&self.session);
            // A subagent with background jobs running in its tree still has work running (TS `busyCounts`).
            let running = |member: &&abi::Member| {
                member.id != self.session
                    && (member.status == abi::SessionStatus::Running || member.jobs > 0)
            };
            self.running = family.members.iter().filter(running).count();
            self.shells = family.shells;
            self.scripts = family.scripts;
            self.family = family.members.into_iter().map(|member| member.id).collect();
            self.cost = family.cost;
        }
        if info || changed.list(&self.session) || !changed.messages.is_empty() {
            self.meter = read
                .context_meter(&self.session)
                .map(|(used, window, generation, consumed, compactions)| Meter {
                    used,
                    window,
                    generation,
                    consumed,
                    compactions,
                })
                // no server meter yet (a reopened session, an older server): read the newest
                // finished step off the transcript instead of showing nothing
                .or_else(|| self.transcript_meter(read));
            self.generation = self.meter.map_or(0, |meter| meter.generation);
        }
        (self.meter.is_some() || self.cost > 0.0).then_some((self.meter, self.cost))
    }
}

impl Last {
    /// The meter as the transcript alone can tell it: the newest finished assistant step weighs
    /// everything it read and wrote, against the window the model catalog lists for its model.
    fn transcript_meter(&mut self, read: &dyn abi::Read) -> Option<Meter> {
        let mut found: Option<(f64, romacode_api::generated::ModelRef)> = None;
        read.messages(&self.session, &mut |messages| {
            found = messages.iter().rev().find_map(|message| match message {
                romacode_api::generated::SessionMessageInfo::Assistant(step) => {
                    let tokens = step.tokens.as_ref()?;
                    let used = tokens.input
                        + tokens.output
                        + tokens.reasoning
                        + tokens.cache.read
                        + tokens.cache.write;
                    (used > 0.0).then(|| (used, step.model.clone()))
                }
                _ => None,
            });
        });
        let (used, model) = found?;
        if self.models.is_none() || self.location != self.models_location {
            self.models = read.models(self.location.as_ref());
            self.models_location = self.location.clone();
        }
        let window = self
            .models
            .as_ref()
            .and_then(|models| {
                models.iter().find(|info| {
                    info.provider_id == model.provider_id
                        && (info.model_id == model.id || info.id == model.id)
                })
            })
            .map_or(0.0, |info| info.limit.context.max(0) as f64);
        Some(Meter { used, window, generation: 1, consumed: used, compactions: 0 })
    }
}

fn view((meter, cost): &(Option<Meter>, f64)) -> Node {
    let muted = |text: String| Node::text([Span::new(text).fg("text.muted")]);
    let mut children = vec![Node::text([Span::new("Context").fg("text.base").bold()])];
    if let Some(meter) = meter {
        let tone = |text: String| Node::text([Span::new(text).fg(meter.band().color())]);
        children.push(tone(meter.tokens()));
        if let Some(line) = meter.used_line() {
            children.push(tone(line));
        }
        if meter.compactions > 0 {
            children.push(muted(format!(
                "compacted \u{d7}{}",
                meter.compactions
            )));
        }
    }
    if *cost > 0.0 {
        children.push(muted(format!("{} spent", money(*cost))));
    }
    Node::column(children)
}

/// K/M abbreviation with the same rounding edge the old compaction meter used: `999,950` and
/// up reads as `1.0M`, so a value never shows as `1,000k`; and `999.9k` never shows as `1000k`.
pub fn abbrev(value: f64) -> String {
    let sign = if value < 0.0 { "-" } else { "" };
    let value = value.abs();
    if value >= 999_950.0 {
        let millions = value / 1_000_000.0;
        if millions.round() >= 100.0 {
            format!("{sign}{}M", millions.round() as u64)
        } else {
            format!("{sign}{millions:.1}M")
        }
    } else if value >= 1_000.0 {
        if value >= 99_950.0 {
            let thousands = (value / 1_000.0).round();
            if thousands < 1_000.0 {
                format!("{sign}{}k", thousands as u64)
            } else {
                format!("{sign}{:.1}k", value / 1_000.0)
            }
        } else {
            format!("{sign}{:.1}k", value / 1_000.0)
        }
    } else {
        format!("{sign}{}", value.round() as u64)
    }
}

pub fn money(value: f64) -> String {
    let cents = (value.abs() * 100.0).round() as u64;
    let sign = if value < 0.0 { "-" } else { "" };
    format!(
        "{sign}${}.{:02}",
        grouped((cents / 100) as f64),
        cents % 100
    )
}

pub fn grouped(value: f64) -> String {
    let digits = format!("{}", value.round() as i64);
    let (sign, digits) = digits.split_at(usize::from(digits.starts_with('-')));
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    format!("{sign}{out}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meter(used: f64, window: f64) -> Meter {
        Meter { used, window, generation: 1, consumed: 0.0, compactions: 0 }
    }

    #[test]
    fn the_sidebar_shows_grouped_tokens_and_the_percent_used() {
        let m = meter(4_786.0, 200_000.0);
        assert_eq!(m.tokens(), "4,786 tokens");
        assert_eq!(m.used_line().as_deref(), Some("2% used"));
        assert_eq!(meter(0.0, 131_072.0).tokens(), "0 tokens");
        assert_eq!(meter(1_234_567.0, 2_000_000.0).tokens(), "1,234,567 tokens");
        assert_eq!(meter(87_300.0, 1_048_576.0).used_line().as_deref(), Some("8% used"));
        // never negative, never NaN: a bad reading clamps instead of printing garbage
        assert_eq!(meter(-5.0, 1_000.0).percent(), Some(0));
        assert_eq!(meter(f64::NAN, 1_000.0).percent(), None);
    }

    #[test]
    fn a_meter_without_a_window_has_no_percent() {
        let m = meter(87_300.0, 0.0);
        assert_eq!(m.percent(), None);
        assert_eq!(m.used_line(), None);
        assert_eq!(m.compact(), "87.3K");
        assert_eq!(m.tokens(), "87,300 tokens");
    }

    #[test]
    fn the_footer_reads_compact_used_and_percent() {
        assert_eq!(meter(4_786.0, 200_000.0).compact(), "4.8K (2%)");
        assert_eq!(meter(512.0, 8_192.0).compact(), "512 (6%)");
        assert_eq!(meter(999_960.0, 1_047_576.0).compact(), "1.0M (95%)");
        assert_eq!(meter(104_757_600.0, 200_000_000.0).compact(), "105M (52%)");
    }

    #[test]
    fn the_band_turns_near_the_window_only() {
        assert_eq!(Band::of(0.0), Band::Normal);
        assert_eq!(Band::of(0.89), Band::Normal);
        assert_eq!(Band::of(0.9), Band::Near);
        assert_eq!(Band::of(1.5), Band::Near);
        // a meter without a window never warns
        assert_eq!(Meter { used: 1_000_000.0, window: 0.0, generation: 1, consumed: 0.0, compactions: 0 }.band(), Band::Normal);
    }

    #[test]
    fn abbrev_rounds_at_the_k_and_m_boundaries() {
        assert_eq!(abbrev(-2_000.0), "-2.0k");
        assert_eq!(abbrev(999.0), "999");
        assert_eq!(abbrev(1_000.0), "1.0k");
        assert_eq!(abbrev(99_949.0), "99.9k");
        assert_eq!(abbrev(99_950.0), "100k");
        assert_eq!(abbrev(999_950.0), "1.0M");
        assert_eq!(abbrev(104_757_600.0), "105M");
    }

    struct Fake {
        meter: Option<(f64, f64, u64, f64, u64)>,
        messages: Vec<romacode_api::generated::SessionMessageInfo>,
        models: Option<std::sync::Arc<[ModelInfo]>>,
    }

    impl abi::Read for Fake {
        fn theme_mode(&self) -> abi::ThemeMode {
            abi::ThemeMode::Dark
        }
        fn color(&self, _token: &str) -> Option<abi::Rgba> {
            None
        }
        fn context_meter(&self, _id: &str) -> Option<(f64, f64, u64, f64, u64)> {
            self.meter
        }
        fn messages(
            &self,
            _id: &str,
            visit: &mut dyn FnMut(&[romacode_api::generated::SessionMessageInfo]),
        ) {
            visit(&self.messages);
        }
        fn models(&self, _location: Option<&abi::LocationRef>) -> Option<std::sync::Arc<[ModelInfo]>> {
            self.models.clone()
        }
    }

    fn step(used: u64) -> romacode_api::generated::SessionMessageInfo {
        serde_json::from_value(serde_json::json!({
            "id": "msg_1",
            "type": "assistant",
            "agent": "roma",
            "model": { "id": "flash", "providerID": "nunes" },
            "content": [],
            "time": { "created": 1 },
            "tokens": { "input": used, "output": 0, "reasoning": 0, "cache": { "read": 0, "write": 0 } },
        }))
        .expect("an assistant step")
    }

    fn catalog(context: i64) -> Option<std::sync::Arc<[ModelInfo]>> {
        let info: ModelInfo = serde_json::from_value(serde_json::json!({
            "id": "nunes/flash",
            "modelID": "flash",
            "providerID": "nunes",
            "name": "flash",
            "capabilities": { "tools": true, "input": ["text"], "output": ["text"] },
            "variants": [],
            "time": { "released": 0 },
            "cost": [],
            "status": "active",
            "enabled": true,
            "limit": { "context": context, "output": 8_192 },
        }))
        .expect("a catalog entry");
        Some(std::sync::Arc::from(vec![info]))
    }

    fn read_fresh(fake: &Fake) -> Model {
        let mut changed = Changed::default();
        changed.all = true;
        Last::new("ses_1").update(fake, &changed, true)
    }

    #[test]
    fn without_a_server_meter_the_context_reads_off_the_newest_finished_step() {
        let fake = Fake { meter: None, messages: vec![step(4_786)], models: catalog(200_000) };
        let (meter, _) = read_fresh(&fake).expect("the section shows");
        let meter = meter.expect("a meter");
        assert_eq!(meter.tokens(), "4,786 tokens");
        assert_eq!(meter.used_line().as_deref(), Some("2% used"));
    }

    #[test]
    fn the_server_meter_wins_over_the_transcript() {
        let fake = Fake {
            meter: Some((9_000.0, 100_000.0, 1, 9_000.0, 0)),
            messages: vec![step(4_786)],
            models: catalog(200_000),
        };
        let (meter, _) = read_fresh(&fake).unwrap();
        assert_eq!(meter.unwrap().tokens(), "9,000 tokens");
    }

    #[test]
    fn an_unknown_window_still_shows_the_tokens() {
        let fake = Fake { meter: None, messages: vec![step(4_786)], models: None };
        let (meter, _) = read_fresh(&fake).unwrap();
        let meter = meter.unwrap();
        assert_eq!(meter.tokens(), "4,786 tokens");
        assert_eq!(meter.used_line(), None);
    }

    #[test]
    fn a_session_with_no_usage_at_all_shows_no_section() {
        let fake = Fake { meter: None, messages: vec![], models: catalog(200_000) };
        assert!(read_fresh(&fake).is_none());
    }
}
