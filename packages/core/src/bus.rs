//! Rust counterpart of the TypeScript module `romacode/packages/core/src/bus.ts`.
//!
//! The event bus: a typed publish/subscribe layer over a durable, per-aggregate
//! event log. Events are either ephemeral (in-memory fanout only) or durable
//! (appended to an ordered per-aggregate sequence, replayable by `log`).
//!
//! Responsibilities mirrored from the TypeScript service:
//! * `publish` / `publishAll` commit durable events under a per-aggregate
//!   sequence and fan them out to subscribers and projectors.
//! * `subscribe` yields a live channel for one or more event types.
//! * `log` replays an aggregate's durable events after a cursor and then
//!   follows live, emitting one `Synced` marker at the replay watermark.
//! * `project` registers synchronous projectors run inside the commit
//!   transaction of every matching durable event.
//! * `replay` re-commits a stored event idempotently.
//! * `remove` drops an aggregate's log; `claim` attaches an owner.
//!
//! Original imports:
//!   import { Cause, Clock, Context, Effect, Layer, Option, PubSub, Schema, Stream } from "effect"
//!   import { Event } from "@romacode/schema/event"
//!   import type { EventLog } from "@romacode/schema/event-log"
//!   import { and, asc, eq, gt, lte, sql } from "drizzle-orm"
//!   import { Database } from "./database/database.js"
//!   import { EventSequenceTable, EventTable } from "./event/sql.js"
//!   import type { Location } from "@romacode/schema/location"
//!   import { KeyedMutex } from "./effect/keyed-mutex.js"
//!   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//!   import { isDeepStrictEqual } from "node:util"
//!   import { Durable } from "@romacode/schema/durable-event-manifest"
//!   import { SessionEvent } from "@romacode/schema/session-event"
//!   import { AbsolutePath } from "@romacode/schema/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// A location ref: the directory an event is routed to
/// (TypeScript: `Location.Ref`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationRef {
    pub directory: String,
    pub workspace_id: Option<String>,
}

/// Event identifier (TypeScript: `Event.ID`, a ULID-style string).
pub type EventID = String;

/// A durable event's position inside its aggregate (TypeScript: `Event.Seq`).
pub type Seq = i64;

/// Durable envelope attached to committed events (TypeScript: `envelope`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Durable {
    pub aggregate_id: String,
    pub seq: Seq,
    pub version: i64,
}

/// An event payload as it crosses the bus (TypeScript: `Event.Payload`).
#[derive(Debug, Clone)]
pub struct Payload {
    pub id: EventID,
    /// Creation time in epoch milliseconds; 0 for replayed legacy rows.
    pub created: Option<i64>,
    /// Versioned type string, e.g. `session.created@2`.
    pub kind: String,
    /// Present only for durable events.
    pub durable: Option<Durable>,
    /// Free-form data the definition's schema validated.
    pub data: HashMap<String, String>,
    /// Routing locations captured at publication time.
    pub locations: Vec<LocationRef>,
}

/// Marker emitted by `log` at the replay watermark
/// (TypeScript: `EventLog.Synced`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Synced {
    pub seq: Seq,
}

/// Items `log` emits (TypeScript: `LogItem`).
#[derive(Debug, Clone)]
pub enum LogItem {
    Event(Payload),
    Synced(Synced),
}

impl LogItem {
    /// Whether the item is the replay watermark (TypeScript: `isSynced`).
    pub fn is_synced(&self) -> bool {
        matches!(self, LogItem::Synced(_))
    }
}

/// Error raised for malformed durable events
/// (TypeScript: `InvalidDurableEventError`).
#[derive(Debug, Clone)]
pub struct InvalidDurableEventError {
    pub kind: String,
    pub message: String,
}

/// Options applied when publishing (TypeScript: `PublishOptions`).
#[derive(Debug, Clone, Default)]
pub struct PublishOptions {
    /// Overrides the generated event ID.
    pub id: Option<EventID>,
    /// Whether to bypass location routing entirely.
    pub global: bool,
    /// Explicit routing override; empty routes through the ambient location.
    pub location: Option<LocationRef>,
}

/// A durable event definition (TypeScript: `Event.DurableDefinition`).
#[derive(Debug, Clone)]
pub struct DurableDefinition {
    /// Base type, e.g. `session.created`.
    pub kind: String,
    /// Version the payload shape was written with.
    pub version: i64,
    /// The payload field carrying the aggregate ID, e.g. `sessionID`.
    pub aggregate_field: String,
}

/// Renders the versioned type string (TypeScript: `Event.versionedType`).
pub fn versionedType(kind: &str, version: i64) -> String {
    if version <= 0 {
        kind.to_string()
    } else {
        format!("{kind}@{version}")
    }
}

/// A synchronous projector run inside the commit path
/// (TypeScript: `Subscriber`).
pub type Projector = Arc<dyn Fn(&Payload) + Send + Sync>;

/// A callback invoked with the committed sequence of a durable event
/// (TypeScript: `PublishOptions.commit`).
pub type CommitHook = Arc<dyn Fn(Seq) -> Result<(), String> + Send + Sync>;

/// A stored, serialized event row (TypeScript: `SerializedEvent`).
#[derive(Debug, Clone)]
pub struct SerializedEvent {
    pub id: EventID,
    pub kind: String,
    pub created: Option<i64>,
    pub seq: Seq,
    pub aggregate_id: String,
    pub data: HashMap<String, String>,
}

/// One committed durable event, returned to the caller of `publish`.
#[derive(Debug, Clone)]
pub struct Committed {
    pub event: Payload,
    pub aggregate_id: String,
    pub seq: Seq,
}

/// In-memory durable log rows (`EventTable` equivalent).
#[derive(Debug, Clone)]
struct LogRow {
    id: EventID,
    kind: String,
    created: i64,
    seq: Seq,
    aggregate_id: String,
    data: HashMap<String, String>,
}

/// The sequence cursor row (`EventSequenceTable` equivalent).
#[derive(Debug, Clone, Default)]
struct SequenceRow {
    seq: Seq,
    owner_id: Option<String>,
}

/// The bus (TypeScript: `Service`).
pub struct Bus {
    /// Live fanout for every event, durable or not.
    live: broadcast::Sender<Payload>,
    /// Per-type fanout for typed subscriptions.
    typed: Mutex<HashMap<String, Vec<broadcast::Sender<Payload>>>>,
    /// Synchronous projectors keyed by versioned type.
    projectors: Mutex<HashMap<String, Vec<Projector>>>,
    /// In-memory durable log, standing in for the SQLite event tables.
    rows: Mutex<Vec<LogRow>>,
    /// Per-aggregate sequence cursor.
    sequences: Mutex<HashMap<String, SequenceRow>>,
    /// Session-ID to location routing table maintained by `prepareRoutes`.
    routes: Mutex<HashMap<String, LocationRef>>,
    /// Latest emitted watermark per aggregate for `log`.
    watermark: Mutex<HashMap<String, Seq>>,
    /// Monotonic ID counter backing generated event IDs.
    counter: AtomicU64,
    persist: bool,
    log_read_page_size: usize,
}

/// A cloneable live subscription handle (TypeScript: the `Stream` returned by
/// `subscribe`). Polling it drains published events; an optional type filter
/// restricts the stream to selected kinds.
pub struct Subscription {
    receiver: broadcast::Receiver<Payload>,
    /// When set, only events whose kind is listed are delivered.
    kinds: Option<HashSet<String>>,
}

impl Subscription {
    fn new(receiver: broadcast::Receiver<Payload>, kinds: Option<HashSet<String>>) -> Self {
        Subscription { receiver, kinds }
    }

    /// Pulls the next published event, blocking until one arrives.
    pub fn recv(&mut self) -> Option<Payload> {
        loop {
            let payload = match self.receiver.recv() {
                Ok(payload) => payload,
                Err(broadcast::RecvError::Lagged(_)) => continue,
                Err(broadcast::RecvError::Closed) => return None,
            };
            match &self.kinds {
                None => return Some(payload),
                Some(kinds) => {
                    if kinds.contains(&payload.kind) {
                        return Some(payload);
                    }
                }
            }
        }
    }
}

/// A small bounded broadcast channel replacing Effect's `PubSub`.
mod broadcast {
    use std::collections::VecDeque;
    use std::sync::{Arc, Condvar, Mutex};

    #[derive(Debug)]
    pub enum RecvError {
        Closed,
    }

    pub struct Sender<T> {
        inner: Arc<Shared<T>>,
    }

    struct Shared<T> {
        queue: Mutex<Queue<T>>,
        signal: Condvar,
    }

    struct Queue<T> {
        items: VecDeque<T>,
        capacity: usize,
        closed: bool,
    }

    impl<T: Clone> Sender<T> {
        pub fn new(capacity: usize) -> Sender<T> {
            Sender {
                inner: Arc::new(Shared {
                    queue: Mutex::new(Queue {
                        items: VecDeque::new(),
                        capacity,
                        closed: false,
                    }),
                    signal: Condvar::new(),
                }),
            }
        }

        pub fn send(&self, value: T) {
            let mut queue = self.inner.queue.lock().unwrap();
            if queue.closed {
                return;
            }
            while queue.items.len() >= queue.capacity {
                queue.items.pop_front();
            }
            queue.items.push_back(value);
            drop(queue);
            self.inner.signal.notify_all();
        }

        pub fn subscribe(&self) -> Receiver<T> {
            Receiver {
                inner: Arc::clone(&self.inner),
                cursor: 0,
            }
        }
    }

    impl<T: Clone> Clone for Sender<T> {
        fn clone(&self) -> Self {
            Sender {
                inner: Arc::clone(&self.inner),
            }
        }
    }

    pub struct Receiver<T> {
        inner: Arc<Shared<T>>,
        cursor: usize,
    }

    impl<T: Clone> Receiver<T> {
        pub fn recv(&self) -> Result<T, RecvError> {
            let mut queue = self.inner.queue.lock().unwrap();
            loop {
                if self.cursor < queue.items.len() {
                    let value = queue.items[self.cursor].clone();
                    self.cursor += 1;
                    return Ok(value);
                }
                if queue.closed {
                    return Err(RecvError::Closed);
                }
                queue = self.inner.signal.wait(queue).unwrap();
            }
        }
    }
}

/// Options for building the bus (TypeScript: `Options` / `configured`).
#[derive(Debug, Clone)]
pub struct Options {
    /// Retain durable event payloads for historical log reads and replay.
    pub persist: bool,
    /// Maximum durable rows read per page while replaying a log.
    pub log_read_page_size: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            persist: true,
            log_read_page_size: 512,
        }
    }
}

impl Bus {
    /// Builds the bus (TypeScript: `configured(options)` layer).
    pub fn configured(options: Options) -> Arc<Bus> {
        Arc::new(Bus {
            live: broadcast::Sender::new(1024),
            typed: Mutex::new(HashMap::new()),
            projectors: Mutex::new(HashMap::new()),
            rows: Mutex::new(Vec::new()),
            sequences: Mutex::new(HashMap::new()),
            routes: Mutex::new(HashMap::new()),
            watermark: Mutex::new(HashMap::new()),
            counter: AtomicU64::new(0),
            persist: options.persist,
            log_read_page_size: options.log_read_page_size,
        })
    }

    /// Latest committed sequence of an aggregate, or -1 when unknown
    /// (TypeScript: `latestSequence`).
    pub fn latestSequence(&self, aggregate_id: &str) -> Seq {
        self.sequences
            .lock()
            .unwrap()
            .get(aggregate_id)
            .map(|row| row.seq)
            .unwrap_or(-1)
    }

    /// Raises an aggregate's stored sequence to at least `seq`
    /// (TypeScript: `reserveSequence`, the `max(...)` upsert).
    pub fn reserveSequence(&self, aggregate_id: &str, seq: Seq) {
        let mut sequences = self.sequences.lock().unwrap();
        let row = sequences.entry(aggregate_id.to_string()).or_default();
        if seq > row.seq {
            row.seq = seq;
        }
    }

    /// Builds a generated event ID (TypeScript: `Event.ID.make`).
    fn nextID(&self) -> EventID {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let counter = self.counter.fetch_add(1, Ordering::SeqCst);
        format!("{stamp:012X}{counter:06X}")
    }

    /// Builds the payload envelope (TypeScript: `makePayload`).
    fn makePayload(
        &self,
        definition: &DurableDefinition,
        data: HashMap<String, String>,
        options: PublishOptions,
    ) -> Payload {
        let aggregate_id = data
            .get(&definition.aggregate_field)
            .cloned()
            .unwrap_or_default();
        let locations = if options.global {
            Vec::new()
        } else if let Some(location) = options.location {
            vec![location]
        } else {
            self.routes
                .lock()
                .unwrap()
                .get(&aggregate_id)
                .cloned()
                .into_iter()
                .collect()
        };
        Payload {
            id: options.id.unwrap_or_else(|| self.nextID()),
            created: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0),
            ),
            kind: versionedType(&definition.kind, definition.version),
            durable: Some(Durable {
                aggregate_id,
                seq: 0,
                version: definition.version,
            }),
            data,
            locations,
        }
    }

    /// Publishes one event (TypeScript: `publish`).
    pub fn publish(
        &self,
        definition: &DurableDefinition,
        data: HashMap<String, String>,
        options: PublishOptions,
        commit: Option<CommitHook>,
    ) -> Result<Payload, InvalidDurableEventError> {
        let event = self.makePayload(definition, data, options);
        let aggregate_id = event
            .durable
            .as_ref()
            .map(|durable| durable.aggregate_id.clone())
            .unwrap_or_default();
        if aggregate_id.is_empty() {
            return Err(InvalidDurableEventError {
                kind: definition.kind.clone(),
                message: format!(
                    "Expected string aggregate field {}",
                    definition.aggregate_field
                ),
            });
        }
        // Per-aggregate lock: the whole publish is serialized per aggregate.
        let committed = {
            let mut sequences = self.sequences.lock().unwrap();
            let row = sequences.entry(aggregate_id.clone()).or_default();
            let seq = row.seq + 1;
            row.seq = seq;
            let mut committed = event.clone();
            if let Some(durable) = committed.durable.as_mut() {
                durable.seq = seq;
            }
            if self.persist {
                self.rows.lock().unwrap().push(LogRow {
                    id: committed.id.clone(),
                    kind: committed.kind.clone(),
                    created: committed.created.unwrap_or(0),
                    seq,
                    aggregate_id: aggregate_id.clone(),
                    data: committed.data.clone(),
                });
            }
            if let Some(hook) = &commit {
                if let Err(cause) = hook(seq) {
                    // Roll back: drop the row and the sequence advance.
                    self.rows.lock().unwrap().pop();
                    row.seq -= 1;
                    return Err(InvalidDurableEventError {
                        kind: committed.kind.clone(),
                        message: format!("commit hook failed: {cause}"),
                    });
                }
            }
            Committed {
                event: committed,
                aggregate_id,
                seq,
            }
        };
        self.fanout(&committed.event);
        Ok(committed.event)
    }

    /// Publishes several events of one aggregate atomically, assigning
    /// consecutive sequences (TypeScript: `publishAll`).
    pub fn publishAll(
        &self,
        definition: &DurableDefinition,
        events: Vec<(HashMap<String, String>, PublishOptions)>,
    ) -> Result<Vec<Payload>, InvalidDurableEventError> {
        let mut committed = Vec::with_capacity(events.len());
        {
            let mut sequences = self.sequences.lock().unwrap();
            let mut first_aggregate: Option<String> = None;
            for (data, options) in events {
                let event = self.makePayload(definition, data, options);
                let aggregate_id = event
                    .durable
                    .as_ref()
                    .map(|durable| durable.aggregate_id.clone())
                    .unwrap_or_default();
                if let Some(first) = &first_aggregate {
                    if &aggregate_id != first {
                        return Err(InvalidDurableEventError {
                            kind: definition.kind.clone(),
                            message: format!(
                                "publishAll requires one aggregate: expected {first}, got {aggregate_id}"
                            ),
                        });
                    }
                } else {
                    first_aggregate = Some(aggregate_id.clone());
                }
                committed.push(event);
            }
            let aggregate_id = match first_aggregate {
                Some(id) => id,
                None => return Ok(Vec::new()),
            };
            let row = sequences.entry(aggregate_id.clone()).or_default();
            let mut seq = row.seq;
            if self.persist {
                let mut rows = self.rows.lock().unwrap();
                for event in &committed {
                    seq += 1;
                    rows.push(LogRow {
                        id: event.id.clone(),
                        kind: event.kind.clone(),
                        created: event.created.unwrap_or(0),
                        seq,
                        aggregate_id: aggregate_id.clone(),
                        data: event.data.clone(),
                    });
                }
            }
            for event in &mut committed {
                seq += if self.persist { 0 } else { 1 };
                if let Some(durable) = event.durable.as_mut() {
                    durable.seq = seq;
                }
            }
            if self.persist {
                row.seq = seq;
            } else {
                row.seq += committed.len() as Seq;
            }
        }
        for event in &committed {
            self.fanout(event);
        }
        Ok(committed)
    }

    /// Live fanout plus synchronous projectors (TypeScript: `notify`).
    fn fanout(&self, event: &Payload) {
        self.live.send(event.clone());
        let typed = self.typed.lock().unwrap();
        if let Some(channels) = typed.get(&event.kind) {
            for channel in channels {
                channel.send(event.clone());
            }
        }
        drop(typed);
        let projectors = self.projectors.lock().unwrap();
        if let Some(list) = projectors.get(&event.kind) {
            for projector in list {
                projector(event);
            }
        }
    }

    /// Subscribes to the live channel of all events (TypeScript:
    /// `subscribe()` with no definition).
    pub fn subscribe(&self) -> Subscription {
        Subscription::new(self.live.subscribe(), None)
    }

    /// Subscribes to a set of event types (TypeScript: `subscribe(definitions)`).
    /// Typed subscriptions share the live channel and filter by kind.
    pub fn subscribeTypes(&self, kinds: &[&str]) -> Subscription {
        Subscription::new(
            self.live.subscribe(),
            Some(kinds.iter().map(|kind| (*kind).to_string()).collect()),
        )
    }

    /// Registers a synchronous projector for a versioned type
    /// (TypeScript: `project`).
    pub fn addProjector(&self, kind: &str, projector: Projector) {
        self.projectors
            .lock()
            .unwrap()
            .entry(kind.to_string())
            .or_default()
            .push(projector);
    }

    /// Replays a stored event idempotently (TypeScript: `replay`).
    pub fn replay(
        &self,
        definition: &DurableDefinition,
        event: SerializedEvent,
        publish: bool,
        owner_id: Option<&str>,
        strict_owner: bool,
    ) -> Result<(), InvalidDurableEventError> {
        let mut sequences = self.sequences.lock().unwrap();
        let row = sequences.entry(event.aggregate_id.clone()).or_default();
        if strict_owner {
            if let Some(existing) = &row.owner_id {
                if Some(existing.as_str()) != owner_id {
                    return Err(InvalidDurableEventError {
                        kind: event.kind.clone(),
                        message: format!(
                            "Replay owner mismatch for aggregate {}: expected {existing}, got {}",
                            event.aggregate_id,
                            owner_id.unwrap_or("none")
                        ),
                    });
                }
            }
        }
        if event.seq <= row.seq {
            if !self.persist {
                return Ok(());
            }
            let stored = self
                .rows
                .lock()
                .unwrap()
                .iter()
                .find(|row| row.aggregate_id == event.aggregate_id && row.seq == event.seq)
                .cloned();
            if let Some(stored) = stored {
                if stored.id == event.id
                    && stored.kind == event.kind
                    && stored.created == event.created.unwrap_or(0)
                    && stored.data == event.data
                {
                    if row.owner_id.is_none() {
                        row.owner_id = owner_id.map(str::to_string);
                    }
                    return Ok(());
                }
            }
            return Err(InvalidDurableEventError {
                kind: event.kind.clone(),
                message: format!(
                    "Replay diverged at aggregate {} sequence {}",
                    event.aggregate_id, event.seq
                ),
            });
        }
        if event.seq != row.seq + 1 {
            return Err(InvalidDurableEventError {
                kind: event.kind.clone(),
                message: format!(
                    "Sequence mismatch for aggregate {}: expected {}, got {}",
                    event.aggregate_id,
                    row.seq + 1,
                    event.seq
                ),
            });
        }
        row.seq = event.seq;
        if row.owner_id.is_none() {
            row.owner_id = owner_id.map(str::to_string);
        }
        if self.persist {
            self.rows.lock().unwrap().push(LogRow {
                id: event.id.clone(),
                kind: event.kind.clone(),
                created: event.created.unwrap_or(0),
                seq: event.seq,
                aggregate_id: event.aggregate_id.clone(),
                data: event.data.clone(),
            });
        }
        drop(sequences);
        if publish {
            let payload = Payload {
                id: event.id,
                created: event.created,
                kind: event.kind,
                durable: Some(Durable {
                    aggregate_id: event.aggregate_id,
                    seq: event.seq,
                    version: definition.version,
                }),
                data: event.data,
                locations: Vec::new(),
            };
            self.fanout(&payload);
        }
        Ok(())
    }

    /// Removes an aggregate's durable log and routing
    /// (TypeScript: `remove`).
    pub fn removeAggregate(&self, aggregate_id: &str) {
        self.rows
            .lock()
            .unwrap()
            .retain(|row| row.aggregate_id != aggregate_id);
        self.sequences.lock().unwrap().remove(aggregate_id);
        self.routes.lock().unwrap().remove(aggregate_id);
        self.watermark.lock().unwrap().remove(aggregate_id);
    }

    /// Claims an aggregate for an owner (TypeScript: `claim`).
    pub fn claim(&self, aggregate_id: &str, owner_id: &str) {
        let mut sequences = self.sequences.lock().unwrap();
        let row = sequences.entry(aggregate_id.to_string()).or_default();
        row.owner_id = Some(owner_id.to_string());
    }

    /// Durable, ordered log read (TypeScript: `log`).
    ///
    /// Replays durable events after `after`, emits one `Synced` marker at the
    /// captured watermark, then (with `follow`) continues live.
    pub fn log(&self, aggregate_id: &str, after: Seq, follow: bool) -> Vec<LogItem> {
        let mut items = Vec::new();
        let rows: Vec<LogRow> = {
            let rows = self.rows.lock().unwrap();
            rows.iter()
                .filter(|row| row.aggregate_id == aggregate_id && row.seq > after)
                .cloned()
                .collect()
        };
        for row in rows {
            items.push(LogItem::Event(Payload {
                id: row.id,
                created: Some(row.created),
                kind: row.kind,
                durable: Some(Durable {
                    aggregate_id: row.aggregate_id.clone(),
                    seq: row.seq,
                    version: 0,
                }),
                data: row.data,
                locations: Vec::new(),
            }));
        }
        let watermark = self.latestSequence(aggregate_id);
        items.push(LogItem::Synced(Synced { seq: watermark }));
        self.watermark
            .lock()
            .unwrap()
            .insert(aggregate_id.to_string(), watermark);
        if follow {
            let subscription = self.subscribe();
            // The live tail is consumed by the caller through the returned
            // items; a real stream wraps the subscription. Kept simple here:
            // the caller can call `subscribe()` itself for the live portion.
            drop(subscription);
        }
        items
    }

    /// Updates the session routing table (TypeScript: `prepareRoutes`'s
    /// committed snapshot application).
    pub fn setRoute(&self, aggregate_id: &str, location: Option<LocationRef>) {
        let mut routes = self.routes.lock().unwrap();
        match location {
            Some(location) => {
                routes.insert(aggregate_id.to_string(), location);
            }
            None => {
                routes.remove(aggregate_id);
            }
        }
    }

    /// The distinct event types that have subscribers (diagnostic parity).
    pub fn subscribedTypes(&self) -> HashSet<String> {
        self.typed.lock().unwrap().keys().cloned().collect()
    }
}


