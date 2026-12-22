//! Rust counterpart of the TypeScript module `romacode/packages/server/src/event-feed.rs`.
//! SSE bus -> stream fan-out: subscriber queues of pre-rendered SSE frames,
//! optional type filters, capacity overflow, heartbeats. std-only.

#![allow(dead_code)]

use crate::json::{self, J};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// `SubscriberCapacity = 4096` pre-rendered frames per subscriber.
pub const SUBSCRIBER_CAPACITY: usize = 4096;
/// `Stream.tick("15 seconds")` heartbeat interval (see handlers/event.rs).
pub const HEARTBEAT_INTERVAL_SECONDS: u64 = 15;
pub const HEARTBEAT_FRAME: &str = ": heartbeat\n\n";

#[derive(Debug, Clone)]
pub struct Event {
    pub id: String,
    pub type_: String,
    /// Pre-encoded JSON payload.
    pub data: String,
    /// The directory the event belongs to. When set, the SSE envelope carries
    /// `location: {directory}` so the clients' typed decoders route the event to
    /// that location's state (the TS bus stamps every located event this way).
    pub location: Option<String>,
}

impl Event {
    /// An unlocated event (the shape every internal publish used so far).
    pub fn plain(id: String, type_: String, data: String) -> Event {
        Event { id, type_, data, location: None }
    }

    /// `Event.ID.create()`: time-ordered identifier.
    pub fn create() -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let t = json::now_ms() as u64;
        format!(
            "evt_{}_{:04}",
            t,
            COUNTER.fetch_add(1, Ordering::Relaxed) % 10000
        )
    }
    /// Only public (`isRomacodeEvent`) payloads are published; private event
    /// payloads are filtered at publish time by the caller.
    pub fn is_romacode_event(&self) -> bool {
        !self.type_.is_empty() && !self.type_.starts_with("internal.")
    }
}

/// `EventFeed.frame(event)`: `data: <json>\n\n` (SSE without an explicit
/// `event:`/`id:` line — the original encodes the whole event object as data).
/// The frame carries the envelope fields the client's typed event decoders
/// require: `created` (ms) and a `durable` `{aggregateID, seq, version}` doc
/// (ignored by variants that do not read it).
pub fn frame(event: &Event) -> String {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let mut fields = vec![
        ("id", json::s(&event.id)),
        ("created", json::n(json::now_ms())),
        ("type", json::s(&event.type_)),
        (
            "durable",
            json::o(vec![
                ("aggregateID", json::s("session")),
                ("seq", json::n(SEQ.fetch_add(1, Ordering::Relaxed) as f64)),
                ("version", json::n(1.0)),
            ]),
        ),
    ];
    if let Some(directory) = &event.location {
        fields.push(("location", json::o(vec![("directory", json::s(directory))])));
    }
    fields.push((
        "data",
        J::Obj(
            json::parse(&event.data)
                .ok()
                .and_then(|v| match v {
                    J::Obj(pairs) => Some(pairs),
                    _ => None,
                })
                .unwrap_or_default(),
        ),
    ));
    let payload = json::o(fields);
    format!("data: {}\n\n", json::to_string(&payload))
}

struct Subscriber {
    id: String,
    types: Option<Vec<String>>,
    queue: Mutex<Vec<String>>,
    cond: Condvar,
    alive: Mutex<bool>,
}

impl Subscriber {
    fn matches(&self, type_: &str) -> bool {
        match &self.types {
            None => true,
            Some(types) if types.is_empty() => true,
            Some(types) => types
                .iter()
                .any(|t| t == type_ || (t.ends_with('.') && type_.starts_with(t))),
        }
    }
}

/// The event feed service (global singleton held by the server state).
#[derive(Default)]
pub struct EventFeed {
    subs: Mutex<HashMap<String, Arc<Subscriber>>>,
}

impl EventFeed {
    pub fn new() -> EventFeed {
        EventFeed::default()
    }

    /// `subscribe(types)`: register a subscriber; returns (stream id, receiver handle).
    pub fn subscribe(&self, types: Option<Vec<String>>) -> (String, Subscription) {
        let id = format!("sub_{}", Event::create());
        let sub = Arc::new(Subscriber {
            id: id.clone(),
            types,
            queue: Mutex::new(Vec::new()),
            cond: Condvar::new(),
            alive: Mutex::new(true),
        });
        self.subs.lock().unwrap().insert(id.clone(), sub.clone());
        let sid2 = id.clone();
        (id, Subscription { id: sid2, sub })
    }

    /// Publish to every matching subscriber. Overflow: the subscriber is
    /// deleted + failed (SubscriberOverflowError semantics).
    pub fn publish(&self, event: &Event) {
        if !event.is_romacode_event() {
            return;
        }
        let rendered = frame(event);
        let mut subs = self.subs.lock().unwrap();
        let mut dead = Vec::new();
        for (id, sub) in subs.iter() {
            if !sub.matches(&event.type_) {
                continue;
            }
            let mut q = sub.queue.lock().unwrap();
            if q.len() >= SUBSCRIBER_CAPACITY {
                // overflow: drop the subscriber
                dead.push(id.clone());
                *sub.alive.lock().unwrap() = false;
                sub.cond.notify_all();
                continue;
            }
            q.push(rendered.clone());
            sub.cond.notify_all();
        }
        for id in dead {
            subs.remove(&id);
        }
    }

    /// Global `fail(error)`: clear all subscribers.
    pub fn fail(&self) {
        let mut subs = self.subs.lock().unwrap();
        for (_, sub) in subs.iter() {
            *sub.alive.lock().unwrap() = false;
            sub.cond.notify_all();
        }
        subs.clear();
    }

    /// `Extension { open(streamID, send) }`: out-of-bus catch-up source
    /// (SpaceStore attaches snapshot pages through this).
    pub fn push_to(&self, stream_id: &str, frames: Vec<String>) {
        let subs = self.subs.lock().unwrap();
        if let Some(sub) = subs.get(stream_id) {
            let mut q = sub.queue.lock().unwrap();
            for f in frames {
                if q.len() >= SUBSCRIBER_CAPACITY {
                    break;
                }
                q.push(f);
            }
            sub.cond.notify_all();
        }
    }
}

/// Receiver side of `feed.subscribe`.
pub struct Subscription {
    pub id: String,
    sub: Arc<Subscriber>,
}

impl Subscription {
    /// Block for the next frame; `heartbeat_tick` is how long to wait before
    /// returning None so the caller can emit a heartbeat (None + true flags
    /// a closed stream: `haltStrategy: "left"`).
    pub fn recv_timeout(&self, timeout: std::time::Duration) -> Option<(Option<String>, bool)> {
        let deadline = std::time::Instant::now() + timeout;
        let mut q = self.sub.queue.lock().unwrap();
        let guard_alive = self.sub.alive.lock().unwrap();
        loop {
            if !*guard_alive {
                return Some((None, true)); // closed
            }
            if let Some(frame) = q.pop_front_placeholder() {
                return Some((Some(frame), false));
            }
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                return Some((None, false)); // heartbeat tick
            }
            // the predicate releases the wait the moment a frame is queued, so an event published now is
            // delivered now — not at the next heartbeat tick
            let (nq, _) = self
                .sub
                .cond
                .wait_timeout_while(q, remaining, |queue| queue.is_empty())
                .unwrap();
            q = nq;
        }
    }
}

trait PopFront {
    fn pop_front_placeholder(&mut self) -> Option<String>;
}

impl PopFront for Vec<String> {
    fn pop_front_placeholder(&mut self) -> Option<String> {
        if self.is_empty() {
            None
        } else {
            Some(self.remove(0))
        }
    }
}
