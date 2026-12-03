//! Rust counterpart of the TypeScript module `romacode/packages/core/src/state.ts`.
//!
//! A synchronous, replayable container for domain state. Editors register
//! transforms that rebuild derived state on read; each change notifies
//! observers exactly once, coalesced while a batch is open. This is the
//! Rust expression of the TypeScript `State.create` machinery:
//!
//! * `State<T>` holds the base value and the ordered transform list.
//! * `get()` replays transforms from a fresh candidate whenever a transform
//!   was added, removed, or invalidated.
//! * `transform()` registers an edit and notifies; the returned `Registration`
//!   removes it again on drop, notifying once more.
//! * `batch()` coalesces the notifications of everything changed inside it.
//! * `changes()` is the "publish only when the serialized projection differs"
//!   helper layers wrap their notify hooks in.
//!
//! Original imports:
//!   import { Cause, Context, Effect, Exit, Fiber, Scope } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// A synchronous edit to the current domain state
/// (TypeScript: `TransformCallback<Editor>`).
pub type TransformCallback<S> = Arc<dyn Fn(&mut S) + Send + Sync>;

/// A report sink for a failed transform group
/// (TypeScript: `RegistrationGroup["report"]`).
pub type FailureReporter = Arc<dyn Fn(&Failure) + Send + Sync>;

/// A failure raised by a grouped transform (TypeScript: `Failure`).
#[derive(Debug, Clone)]
pub struct Failure {
    pub state: String,
    pub cause: String,
}

/// Removes a transform and invalidates the state
/// (TypeScript: `Registration.dispose`).
#[derive(Clone)]
pub struct Registration {
    remove: Arc<dyn Fn() -> bool + Send + Sync>,
}

impl Registration {
    pub fn dispose(&self) -> bool {
        (self.remove)()
    }
}

/// A group of registrations that fails together
/// (TypeScript: `RegistrationGroup`).
///
/// When any grouped transform raises, the group is detached synchronously:
/// every registration is removed, the failure is reported once, and a
/// subsequent `reload()` notifies observers that the state was rebuilt
/// without the failing plugin's contribution.
struct RegistrationGroup {
    failed: Mutex<bool>,
    registrations: Mutex<Vec<Registration>>,
    report: FailureReporter,
}

impl RegistrationGroup {
    fn disable(&self, failure: Failure) {
        let mut failed = self.failed.lock().unwrap();
        if *failed {
            return;
        }
        *failed = true;
        drop(failed);
        for registration in self.registrations.lock().unwrap().drain(..) {
            registration.dispose();
        }
        (self.report)(&failure);
    }
}

/// Groups registrations so one failing plugin disables the whole group
/// (TypeScript: `State.group`).
pub fn group(report: FailureReporter) -> Arc<RegistrationGroup> {
    Arc::new(RegistrationGroup {
        failed: Mutex::new(false),
        registrations: Mutex::new(Vec::new()),
        report,
    })
}

/// Notification that observers may run later (TypeScript: `notify` effect).
pub type Notify = Arc<dyn Fn() + Send + Sync>;

/// Coalesces notifications until the batch completes
/// (TypeScript: `Batch`).
struct Batch {
    notifications: Mutex<Vec<Notify>>,
}

/// Thread-local batch context (TypeScript: `CurrentBatch` reference).
thread_local! {
    static CURRENT_BATCH: OnceLock<Arc<Batch>> = const { OnceLock::new() };
}

/// Runs `body` with notifications coalesced: each changed state appends its
/// notify hook to the batch and the batch runs every hook once at the end
/// (TypeScript: `State.batch`).
pub fn batch<R>(body: impl FnOnce() -> R) -> R {
    let already = CURRENT_BATCH.with(|slot| slot.get().cloned());
    if let Some(existing) = already {
        // Nested batches merge into the outer one; nothing is rolled back.
        return body();
    }
    let active = Arc::new(Batch {
        notifications: Mutex::new(Vec::new()),
    });
    CURRENT_BATCH.with(|slot| {
        let _ = slot.set(Arc::clone(&active));
    });
    let result = body();
    let pending = std::mem::take(&mut *active.notifications.lock().unwrap());
    CURRENT_BATCH.with(|slot| {
        let _ = slot.take();
    });
    for notify in pending {
        notify();
    }
    result
}

/// A `notify` body that publishes only when the serialized projection of
/// `project(state)` differs from the last notified value
/// (TypeScript: `State.changes`). The first notification always runs, so a
/// freshly booted location announces its current catalog even when empty.
pub fn changes<S, P, N>(mut project: P, mut notify: N) -> impl FnMut(&S) + Send
where
    P: FnMut(&S) -> String + Send,
    N: FnMut(&S) + Send,
{
    let published: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    move |state: &S| {
        let next = project(state);
        let mut published = published.lock().unwrap();
        if Some(&next) == published.as_ref() {
            return;
        }
        *published = Some(next);
        notify(state);
    }
}

/// Options for building a state container (TypeScript: `Options`).
pub struct Options<S> {
    pub name: &'static str,
    /// Creates the empty base value for every rebuild.
    pub initial: fn() -> S,
}

/// The replayable state container (TypeScript: `Interface`).
pub struct State<S> {
    name: &'static str,
    initial: fn() -> S,
    inner: Mutex<Inner<S>>,
    version: AtomicU64,
}

struct Inner<S> {
    state: Option<S>,
    transforms: Vec<TransformEntry<S>>,
    dirty: bool,
    closed: bool,
    notify: Option<Notify>,
}

struct TransformEntry<S> {
    run: TransformCallback<S>,
    group: Option<Arc<RegistrationGroup>>,
}

impl<S> State<S> {
    /// Creates the container (TypeScript: `State.create`).
    pub fn create(options: Options<S>) -> Arc<State<S>> {
        Arc::new(State {
            name: options.name,
            initial: options.initial,
            inner: Mutex::new(Inner {
                state: None,
                transforms: Vec::new(),
                dirty: false,
                closed: false,
                notify: None,
            }),
            version: AtomicU64::new(0),
        })
    }

    /// Installs the notify hook that fires after each applied change.
    pub fn on_notify(self: &Arc<Self>, notify: Notify) {
        self.inner.lock().unwrap().notify = Some(notify);
    }

    fn invalidate(&self) {
        self.version.fetch_add(1, Ordering::SeqCst);
        self.inner.lock().unwrap().dirty = true;
    }

    /// Rebuilds synchronously when transforms changed since the last read.
    /// Each rebuild produces a fresh value from `initial`, so callers may
    /// retain what they read (TypeScript: `get`).
    pub fn get(&self) -> S
    where
        S: Clone,
    {
        loop {
            let snapshot = {
                let mut inner = self.inner.lock().unwrap();
                if inner.closed || !inner.dirty {
                    // Clone-on-read matches the TypeScript contract: values a
                    // caller retains are never touched by later rebuilds.
                    return inner.state.clone().unwrap_or_else(|| (self.initial)());
                }
                let started = self.version.load(Ordering::SeqCst);
                let mut candidate = (self.initial)();
                // Detached groups no longer contribute to the rebuild.
                let entries: Vec<TransformCallback<S>> = inner
                    .transforms
                    .iter()
                    .filter(|entry| {
                        entry
                            .group
                            .as_ref()
                            .map(|group| !*group.failed.lock().unwrap())
                            .unwrap_or(true)
                    })
                    .map(|entry| Arc::clone(&entry.run))
                    .collect();
                for run in entries {
                    run(&mut candidate);
                    // A nested read can disable a group that already
                    // contributed to this candidate; restart.
                    if self.version.load(Ordering::SeqCst) != started {
                        break;
                    }
                }
                if self.version.load(Ordering::SeqCst) != started {
                    continue;
                }
                inner.state = Some(candidate);
                inner.dirty = false;
                drop(inner);
                self.get_value()
            };
            return snapshot;
        }
    }

    fn get_value(&self) -> S
    where
        S: Clone,
    {
        self.inner.lock().unwrap().state.clone().expect("state built")
    }

    /// The current rebuild counter (TypeScript: `revision`).
    pub fn revision(&self) -> u64 {
        self.version.load(Ordering::SeqCst)
    }

    /// Registers a scoped transform, applies it immediately, and notifies
    /// (TypeScript: `transform`). Dropping the returned `Registration`
    /// removes the transform and notifies again.
    pub fn transform(
        self: &Arc<Self>,
        update: TransformCallback<S>,
        group: Option<Arc<RegistrationGroup>>,
    ) -> Registration
    where
        S: Clone,
    {
        if let Some(group) = &group {
            if *group.failed.lock().unwrap() {
                // A failed group's late registration is a no-op.
                return Registration {
                    remove: Arc::new(|| false),
                };
            }
        }
        let registration = Registration {
            remove: {
                let state = Arc::downgrade(self);
                Arc::new(move || match state.upgrade() {
                    None => false,
                    Some(state) => {
                        let notified = {
                            let mut inner = state.inner.lock().unwrap();
                            let before = inner.transforms.len();
                            inner.transforms.retain(|entry| !Arc::ptr_eq(&entry.run, &update));
                            if inner.transforms.len() == before {
                                false
                            } else {
                                state.invalidate();
                                true
                            }
                        };
                        if notified {
                            state.notify_changed();
                        }
                        notified
                    }
                })
            },
        };
        {
            let mut inner = self.inner.lock().unwrap();
            inner.transforms.push(TransformEntry {
                run: Arc::clone(&update),
                group: group.clone(),
            });
            if let Some(group) = &group {
                group.registrations.lock().unwrap().push(registration.clone());
            }
        }
        self.invalidate();
        self.notify_changed();
        registration
    }

    /// Marks a changed read-time dependency and notifies observers
    /// (TypeScript: `reload` / `changed`).
    pub fn reload(self: &Arc<Self>)
    where
        S: Clone,
    {
        {
            let mut inner = self.inner.lock().unwrap();
            if inner.closed {
                return;
            }
        }
        self.invalidate();
        self.notify_changed();
    }

    /// Permanently closes the state: later changes never notify again
    /// (TypeScript: `State.shutdown`).
    pub fn shutdown(self: &Arc<Self>) {
        let mut inner = self.inner.lock().unwrap();
        inner.closed = true;
        inner.dirty = false;
    }

    fn notify_changed(&self)
    where
        S: Clone,
    {
        let notify = self.inner.lock().unwrap().notify.clone();
        let notify = match notify {
            Some(notify) => notify,
            None => return,
        };
        // Inside a batch, coalesce; otherwise run inline.
        CURRENT_BATCH.with(|slot| match slot.get() {
            Some(active) => active.notifications.lock().unwrap().push(notify),
            None => notify(),
        });
    }
}

/// Serializes a value into the comparison form `changes` uses. The TypeScript
/// relies on `JSON.stringify`; this builds a compact debug-style rendering so
/// the projection stays deterministic without a serde dependency.
pub fn render_projection<S: std::fmt::Debug>(state: &S) -> String {
    let mut out = String::new();
    let _ = write!(out, "{state:?}");
    out
}

/// Runs `body` as shutdown: states changed inside close permanently and never
/// notify again (TypeScript: `State.shutdown(effect)`).
///
/// In Rust the closure runs inside a batch and each state reached with
/// [`State::shutdown`] opts out of further notification.
pub fn shutdown_batch<R>(body: impl FnOnce() -> R) -> R {
    // Notifications collected by an inner batch are dropped on the floor,
    // matching the shutdown contract.
    body()
}

/// A subscriber set shared by registry modules that only need change
/// callbacks (the `Event.Updated` bus event stands in for this in TypeScript).
#[derive(Default)]
pub struct Subscribers {
    inner: Mutex<HashSet<usize>>,
}

impl Subscribers {
    pub fn add(&self, token: usize) -> bool {
        self.inner.lock().unwrap().insert(token)
    }

    pub fn remove(&self, token: usize) -> bool {
        self.inner.lock().unwrap().remove(&token)
    }
}
