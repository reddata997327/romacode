//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/generation.ts`.
//!
// Original imports:
//   import { Clock, Duration, Effect, Schedule, Schema, Stream } from "effect"
//   import { AIError, TimeoutError } from "./schema/errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

/// `Status = Schema.Literals(["running", "completed", "error"])`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Running,
    Completed,
    Error,
}

/// Why a generation ended in `error`.
/// `Reason = Schema.Literals(["failed", "cancelled", "expired"])`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Failed,
    Cancelled,
    Expired,
}

/// Provider-neutral view of one generation observation.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub id: String,
    pub status: Status,
    /// Set when `status` is `Error`.
    pub reason: Option<Reason>,
    /// Normalized 0..1 when the provider reports progress.
    pub progress: Option<f64>,
}

/// The package error type (`AIError` in `schema/errors.ts`). The port keeps
/// the shape data-only; the reason tag mirrors the schema's error variants.
#[derive(Debug, Clone, PartialEq)]
pub struct AIError {
    pub reason_tag: &'static str,
    pub message: String,
    /// `TimeoutError.timeoutMs` when the reason is a timeout.
    pub timeout_ms: Option<u64>,
}

/// Route-owned generation operations for one generation. The media route
/// decodes its serializable token once (from the submission response or a
/// `resume` input) and closes over it, so `Generation` never sees the token's
/// shape.
///
/// The port turns the three effect fields into trait methods; a route type
/// implements this trait and must be clonable so `refresh()` can rebuild a
/// `Generation`.
pub trait GenerationRoute<Response>: Clone {
    fn status(&self) -> Result<Snapshot, AIError>;
    fn result(&self) -> Result<Response, AIError>;
    /// `cancel?: Effect<void, AIError>`: absent by default.
    fn cancel(&self) -> Option<Result<(), AIError>> {
        None
    }
}

/// Closure-backed route used by callers that hold plain functions.
#[derive(Clone)]
pub struct ClosureRoute<Response> {
    pub status: Rc<dyn Fn() -> Result<Snapshot, AIError>>,
    pub result: Rc<dyn Fn() -> Result<Response, AIError>>,
    pub cancel: Option<Rc<dyn Fn() -> Result<(), AIError>>>,
}

impl<Response: Clone> GenerationRoute<Response> for ClosureRoute<Response> {
    fn status(&self) -> Result<Snapshot, AIError> {
        (self.status)()
    }
    fn result(&self) -> Result<Response, AIError> {
        (self.result)()
    }
    fn cancel(&self) -> Option<Result<(), AIError>> {
        self.cancel.as_ref().map(|f| f())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Poll {
    /// Poll interval in millis; `None` uses `DEFAULT_POLL_INTERVAL`.
    pub interval_millis: Option<u64>,
    /// Poll deadline in millis; `None` uses `DEFAULT_POLL_TIMEOUT`.
    pub timeout_millis: Option<u64>,
}

pub type AwaitOptions = Poll;

/// Defaults from the original: `Duration.seconds(5)` and `Duration.minutes(10)`.
pub const DEFAULT_POLL_INTERVAL_MILLIS: u64 = 5_000;
pub const DEFAULT_POLL_TIMEOUT_MILLIS: u64 = 600_000;

/// `ProgressEvent = { type: "generation-progress", id, progress? }`
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub id: String,
    pub progress: Option<f64>,
}

/// `Event = Observation | { type: "generation-finished", id, status, reason? }`
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Progress(Observation),
    Finished { id: String, status: Status, reason: Option<Reason> },
}

pub fn isTerminal(status: Status) -> bool {
    status != Status::Running
}

fn now_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Route-owned serializable JSON; pass it to the modality's `resume` from
/// another process. The port keeps it as an opaque string.
pub type GenerationToken = String;

/// `Generation<Response>`: one media generation being observed.
#[derive(Clone)]
pub struct Generation<R> {
    pub route: R,
    /// Route-owned serializable token.
    pub token: GenerationToken,
    pub id: String,
    pub status: Status,
    pub reason: Option<Reason>,
    pub progress: Option<f64>,
}

impl<R: GenerationRoute<Response>, Response: Clone> Generation<R> {
    pub fn new(route: R, token: GenerationToken, snapshot: Snapshot) -> Self {
        Generation {
            route,
            token,
            id: snapshot.id.clone(),
            status: snapshot.status,
            reason: snapshot.reason,
            progress: snapshot.progress,
        }
    }

    /// `get snapshot()`.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot { id: self.id.clone(), status: self.status, reason: self.reason, progress: self.progress }
    }

    /// `get terminal()`.
    pub fn terminal(&self) -> bool {
        isTerminal(self.status)
    }

    /// `refresh()`: a new `Generation` from the route's latest status.
    pub fn refresh(&self) -> Result<Generation<R>, AIError> {
        let snapshot = self.route.status()?;
        Ok(Generation {
            route: self.route.clone(),
            token: self.token.clone(),
            id: snapshot.id.clone(),
            status: snapshot.status,
            reason: snapshot.reason,
            progress: snapshot.progress,
        })
    }

    /// `result()`: fetch the result without polling; non-completed terminal
    /// generations fail with the provider's terminal body.
    pub fn result(&self) -> Result<Response, AIError> {
        self.route.result()
    }

    /// `await(options)`: poll until the generation reaches a terminal status,
    /// then fetch the result. Fails with a `Timeout` reason on deadline.
    /// (The effect-based scheduler becomes a loop with an explicit deadline
    /// check; polling yields between attempts.)
    pub fn await_generation(&self, options: Option<AwaitOptions>) -> Result<Response, AIError> {
        let timeout = options.and_then(|o| o.timeout_millis).unwrap_or(DEFAULT_POLL_TIMEOUT_MILLIS);
        let interval = options.and_then(|o| o.interval_millis).unwrap_or(DEFAULT_POLL_INTERVAL_MILLIS);
        let deadline = now_millis().saturating_add(timeout);
        let mut current = self.clone();
        while !current.terminal() {
            if now_millis() >= deadline {
                return Err(timeout_error(&current.id, timeout));
            }
            current = current.refresh()?;
            if current.terminal() {
                break;
            }
            // `Schedule.spaced(interval)`, bounded by the remaining time.
            let remaining = deadline.saturating_sub(now_millis());
            if remaining > 0 {
                std::thread::sleep(std::time::Duration::from_millis(interval.min(remaining)));
            }
        }
        // Non-completed terminal states also go through `result` so the route
        // can surface its provider failure body.
        current.result()
    }

    /// `cancel()`: no-op when the route has no cancel operation.
    pub fn cancel(&self) -> Result<(), AIError> {
        match self.route.cancel() {
            Some(result) => result,
            None => Ok(()),
        }
    }

    /// `events(options)`: status observations, ending after the first terminal
    /// observation. Each poll and each sleep between polls is bounded by the
    /// time remaining until `poll.timeout`, so a hung status request or a long
    /// interval fails at the deadline instead of stalling. The original
    /// returns an effect `Stream`; the port returns the collected sequence.
    pub fn events(&self, options: Option<AwaitOptions>) -> Result<Vec<Event>, AIError> {
        if self.terminal() {
            return Ok(vec![self.event()]);
        }
        let timeout = options.and_then(|o| o.timeout_millis).unwrap_or(DEFAULT_POLL_TIMEOUT_MILLIS);
        let interval = options.and_then(|o| o.interval_millis).unwrap_or(DEFAULT_POLL_INTERVAL_MILLIS);
        let deadline = now_millis().saturating_add(timeout);
        let mut events = Vec::new();
        let mut current = self.clone();
        loop {
            if now_millis() >= deadline {
                return Err(timeout_error(&current.id, timeout));
            }
            current = current.refresh()?;
            events.push(current.event());
            if current.terminal() {
                break;
            }
            let remaining = deadline.saturating_sub(now_millis());
            if remaining > 0 {
                std::thread::sleep(std::time::Duration::from_millis(interval.min(remaining)));
            }
        }
        Ok(events)
    }

    fn event(&self) -> Event {
        if self.terminal() {
            return Event::Finished { id: self.id.clone(), status: self.status, reason: self.reason };
        }
        Event::Progress(Observation { id: self.id.clone(), progress: self.progress })
    }
}

/// `resultEvents(generation, expand, options)`: events followed by the expanded
/// result, with the result fetch bounded by the same `poll.timeout` deadline.
pub fn resultEvents<R, Response, A>(
    generation: &Generation<R>,
    expand: impl Fn(Response) -> Vec<A>,
    options: Option<AwaitOptions>,
) -> Result<Vec<Result<EventOrItem<A>, AIError>>, AIError>
where
    R: GenerationRoute<Response>,
    Response: Clone,
    A: Clone,
{
    let timeout = options.and_then(|o| o.timeout_millis).unwrap_or(DEFAULT_POLL_TIMEOUT_MILLIS);
    let deadline = now_millis().saturating_add(timeout);
    let mut out: Vec<Result<EventOrItem<A>, AIError>> = Vec::new();
    for event in generation.events(options)? {
        if matches!(event, Event::Finished { .. }) {
            continue;
        }
        out.push(Ok(EventOrItem::Event(event)));
    }
    if now_millis() >= deadline {
        return Err(timeout_error(&generation.id, timeout));
    }
    match generation.result() {
        Ok(response) => {
            for item in expand(response) {
                out.push(Ok(EventOrItem::Item(item)));
            }
            Ok(out)
        }
        Err(error) => Ok(vec![Err(error)]),
    }
}

/// Unified element of `resultEvents`.
#[derive(Debug, Clone, PartialEq)]
pub enum EventOrItem<A> {
    Event(Event),
    Item(A),
}

/// `timeoutError(id, timeout)`.
fn timeout_error(id: &str, timeout_millis: u64) -> AIError {
    AIError {
        reason_tag: "Timeout",
        message: format!("Generation {id} did not finish within {timeout_millis} ms"),
        timeout_ms: Some(timeout_millis.min(u64::MAX)),
    }
}
