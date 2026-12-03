//! Rust counterpart of the TypeScript module `romacode/packages/client/src/shared-events.ts`.
//!
//! Original imports:
//!   export * as SharedEvents from "./shared-events.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// The members of event union `A` whose type matches one of `Type`,
/// including `rpc.*` events. `SelectedEvent` is a compile-time concept in
/// the original; this mirror models it as the accepted type filter.
pub type SelectedEvent = String;

/// `SubscribeOptions<Type>`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubscribeOptions {
    /// Only deliver events whose type is listed here.
    pub types: Option<Vec<String>>,
    /// Cooperative abort flag polled by the connection loop.
    pub aborted: Arc<Mutex<bool>>,
    /// Reports transport activity on the shared stream, including keepalive
    /// frames that carry no event. The original is a callback; this mirror
    /// exposes it as an optional function pointer.
    pub onActivity: Option<fn()>,
}

/// A server event: `{ type: string; data: unknown }`.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub r#type: String,
    pub data: EventData,
}

/// Opaque event payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum EventData {
    #[default]
    None,
    Raw(Vec<(String, String)>),
}

impl Event {
    pub fn new(r#type: &str) -> Event {
        Event {
            r#type: r#type.to_string(),
            data: EventData::None,
        }
    }
}

/// Connection state shared by all subscribers of one stream.
struct Connection {
    controller_aborted: bool,
    subscribers: Vec<usize>,
    connected: Option<Event>,
}

/// Completion of the stream: an error or a clean end.
#[derive(Debug, Clone, PartialEq)]
pub enum Completion {
    Error(String),
    Done,
}

enum PendingItem {
    Event(Event),
    Finish(Completion),
}

/// The shared-events multiplexer: one upstream connection fans out to many
/// filtered subscribers. Created by `make(connect)`.
pub struct SharedEvents {
    /// The upstream connect function, `AsyncIterable` in the original.
    connect: fn(&Arc<Mutex<bool>>, &dyn Fn()) -> Vec<Event>,
    state: Arc<Mutex<SharedState>>,
    next_subscriber_id: AtomicUsize,
    /// Buffer capacity before a subscriber fails.
    capacity: usize,
}

struct SharedState {
    current: Option<Connection>,
}

impl SharedEvents {
    /// `SharedEvents.make(connect)`.
    pub fn make(connect: fn(&Arc<Mutex<bool>>, &dyn Fn()) -> Vec<Event>) -> SharedEvents {
        SharedEvents {
            connect,
            state: Arc::new(Mutex::new(SharedState { current: None })),
            next_subscriber_id: AtomicUsize::new(0),
            capacity: 4_096,
        }
    }
}

/// Handle shared between the multiplexer and its subscribers.
struct SharedEventsHandle {
    connect: fn(&Arc<Mutex<bool>>, &dyn Fn()) -> Vec<Event>,
    state: Arc<Mutex<SharedState>>,
    subscribers: Arc<Mutex<Vec<SubscriberState>>>,
    next_id: Arc<AtomicUsize>,
    capacity: usize,
}

struct SubscriberState {
    id: usize,
    types: Option<HashSet<String>>,
    queued: Vec<Event>,
    pending: Vec<Arc<Mutex<Vec<PendingItem>>>>,
    completion: Option<Completion>,
    activity: Option<fn()>,
    finished: bool,
}

impl SharedEvents {
    /// `subscribe(options)` - attach a subscriber; `Subscriber::next()`
    /// drives the iterator. `server.connected` always comes through so a
    /// filtered subscriber still sees reconnects and can resync.
    pub fn subscribe(&self, options: Option<SubscribeOptions>) -> SharedEventsSubscriber {
        let options = options.unwrap_or_default();
        let types = options
            .types
            .as_ref()
            .filter(|t| !t.is_empty())
            .map(|t| t.iter().cloned().collect::<HashSet<String>>());
        let handle = Arc::new(SharedEventsHandle {
            connect: self.connect,
            state: self.state.clone(),
            subscribers: Arc::new(Mutex::new(Vec::new())),
            next_id: Arc::new(AtomicUsize::new(0)),
            capacity: self.capacity,
        });
        let id = handle.next_id.fetch_add(1, Ordering::SeqCst);
        handle.subscribers.lock().map(|mut subs| {
            subs.push(SubscriberState {
                id,
                types,
                queued: Vec::new(),
                pending: Vec::new(),
                completion: None,
                activity: options.onActivity,
                finished: false,
            })
        }).ok();
        SharedEventsSubscriber { handle, id }
    }
}

pub struct SharedEventsSubscriber {
    handle: Arc<SharedEventsHandle>,
    id: usize,
}

impl SharedEventsSubscriber {
    /// `next()` - either an event or the end of the stream.
    pub fn next(&mut self) -> Result<Option<Event>, String> {
        let mut subs = self
            .handle
            .subscribers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(sub) = subs.iter_mut().find(|s| s.id == self.id) {
            if sub.completion.is_some() {
                return match sub.completion.clone().unwrap() {
                    Completion::Error(message) => Err(message),
                    Completion::Done => Ok(None),
                };
            }
            if let Some(event) = sub.queued.first() {
                let event = event.clone();
                sub.queued.remove(0);
                return Ok(Some(event));
            }
        }
        // Nothing buffered: pull the upstream connection once, fan out, retry.
        let aborted = Arc::new(Mutex::new(false));
        let events = (self.handle.connect)(&aborted, &|| {});
        let mut delivered: Option<Event> = None;
        for event in events {
            let (types, activity) = match subs.iter().find(|s| s.id == self.id) {
                Some(sub) => (sub.types.clone(), sub.activity),
                None => return Ok(None),
            };
            let pass = types
                .as_ref()
                .map(|types| event.r#type == "server.connected" || types.contains(&event.r#type))
                .unwrap_or(true);
            if !pass {
                continue;
            }
            if let Some(activity) = activity {
                activity();
            }
            if event.r#type == "server.connected" {
                if let Ok(mut state) = self.handle.state.lock() {
                    if let Some(connection) = state.current.as_mut() {
                        connection.connected = Some(event.clone());
                    }
                }
            }
            if delivered.is_none() {
                delivered = Some(event);
                continue;
            }
            if let Some(sub) = subs.iter_mut().find(|s| s.id == self.id) {
                if sub.queued.len() >= self.handle.capacity {
                    let message = format!("Event subscriber exceeded its {}-event capacity", self.handle.capacity);
                    sub.completion = Some(Completion::Error(message.clone()));
                    sub.queued.clear();
                    return Err(message);
                }
                sub.queued.push(event);
            }
        }
        Ok(delivered)
    }

    /// `return()` - finish the subscriber and detach it from the connection.
    pub fn return_(&mut self) {
        let mut subs = self
            .handle
            .subscribers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(sub) = subs.iter_mut().find(|s| s.id == self.id) {
            sub.completion = Some(Completion::Done);
            sub.queued.clear();
            sub.finished = true;
        }
        // Drop the shared connection when the last subscriber leaves.
        if let Ok(mut state) = self.handle.state.lock() {
            if let Some(connection) = state.current.as_mut() {
                connection.subscribers.retain(|s| *s != self.id);
                if connection.subscribers.is_empty() {
                    connection.controller_aborted = true;
                    connection.connected = None;
                    state.current = None;
                }
            }
        }
    }
}
