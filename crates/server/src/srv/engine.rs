//! Engine: the background scheduler for engine tasks (Roma:
//! server/engine.go, re-based onto the roma agent runners). Every tick:
//!   1. for each running task: plan if no open intents (planner round),
//!   2. run up to N intents per tick with the worker loop,
//!   3. when goals are met and no open intents remain: mark task done and
//!      render the report.

use super::constants as c;
use super::store::Store;
use super::RomaError;
use romacode_server::agent::planner::Planner;
use romacode_server::agent::worker::Worker;
use romacode_server::AppState;
use romacode_server::json::{self, J};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Engine {
    state: Arc<AppState>,
    store: &'static Store,
    logs: Arc<super::logs::LogCapture>,
    running: AtomicBool,
    stop: AtomicBool,
    ticks: Mutex<u64>,
}

impl Engine {
    pub fn new(state: Arc<AppState>, logs: Arc<super::logs::LogCapture>) -> Engine {
        Engine {
            state,
            store: Store::shared(),
            logs,
            running: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            ticks: Mutex::new(0),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Start spawns the scheduler thread (Go: engine goroutine).
    pub fn start(self: &Arc<Self>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        self.stop.store(false, Ordering::SeqCst);
        let engine = self.clone();
        let spawned = std::thread::Builder::new()
            .name("roma-engine".into())
            .spawn(move || engine.loop_forever());
        if spawned.is_err() {
            self.running.store(false, Ordering::SeqCst);
        }
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    fn loop_forever(self: Arc<Self>) {
        self.logs.info("engine loop started");
        loop {
            if self.stop.load(Ordering::SeqCst) {
                self.running.store(false, Ordering::SeqCst);
                self.logs.info("engine loop stopped");
                return;
            }
            if let Err(e) = self.tick() {
                self.logs.error(&format!("engine tick: {}", e.0));
            }
            std::thread::sleep(Duration::from_millis(1500));
        }
    }

    /// Tick runs one scheduler round (exported for tests).
    pub fn tick(&self) -> super::Result<u32> {
        let mut t = self.ticks.lock().unwrap();
        *t += 1;
        let tick_no = *t;
        drop(t);
        let mut actions = 0u32;

        let tasks = self.store.list_tasks(200)?;
        for task in tasks {
            if task.status != c::TASK_RUNNING {
                continue;
            }
            let goal = if task.goal.trim().is_empty() {
                task.name.clone()
            } else {
                task.goal.clone()
            };
            let session = task.session_id.clone();
            let work_dir = self.work_dir_of(&task);
            // 1. planner round when the frontier is empty
            let open = self.store.open_intents(task.exploration_id, 1)?;
            if open.is_empty() {
                let planner = Planner::new(&self.state, &session);
                match planner.plan(&goal) {
                    Ok(added) if added > 0 => {
                        self.logs.info(&format!("task {}: planner added {added} intent(s)", task.id));
                        actions += 1;
                    }
                    Ok(_) => {}
                    Err(e) => self.logs.warn(&format!("task {}: planner error: {e}", task.id)),
                }
            }
            // 2. worker round: run up to 2 intents per tick
            let worker = Worker::new(&self.state, &session, &work_dir);
            match worker.run_all(&goal, 2) {
                Ok(ran) if ran > 0 => {
                    self.logs.info(&format!("task {}: worker ran {ran} intent(s)", task.id));
                    actions += 1;
                }
                Ok(_) => {}
                Err(e) => {
                    self.logs.error(&format!("task {}: worker error: {e}", task.id));
                    let _ = self.store.set_task_status(task.id, c::TASK_FAILED);
                    continue;
                }
            }
            // 3. completion check: goals met + no open intents -> done
            let open_left = self.store.open_intents(task.exploration_id, 1)?;
            let goals_met = self.store.goals_met(task.exploration_id)?;
            if open_left.is_empty() && goals_met {
                let _ = self.store.set_task_status(task.id, c::TASK_DONE);
                let _ = self.store.set_exploration_status(task.exploration_id, c::EXPL_ACHIEVED);
                let _ = super::report::save(&self.store, task.id);
                self.logs
                    .info(&format!("task {}: goals met -> done (report rendered)", task.id));
                actions += 1;
            } else if open_left.is_empty() && !goals_met && tick_no % 20 == 0 {
                // idle re-plan every ~30s so new goals/hints get intents
                let planner = Planner::new(&self.state, &session);
                match planner.plan(&goal) {
                    Ok(added) if added > 0 => {
                        self.logs
                            .info(&format!("task {}: idle re-plan added {added} intent(s)", task.id));
                        actions += 1;
                    }
                    _ => {}
                }
            }
        }
        Ok(actions)
    }

    /// RunTaskOnce performs one synchronous scheduler round for one task
    /// (manual "run now" control; Go: task run trigger).
    pub fn run_task_once(&self, task_id: i64) -> super::Result<J> {
        let task = self
            .store
            .get_task(task_id)?
            .ok_or_else(|| RomaError(format!("task {task_id} not found")))?;
        let goal = if task.goal.trim().is_empty() {
            task.name.clone()
        } else {
            task.goal.clone()
        };
        let session = task.session_id.clone();
        let work_dir = self.work_dir_of(&task);
        let planner = Planner::new(&self.state, &session);
        let intents_added = planner.plan(&goal).map_err(RomaError::from)?;
        let worker = Worker::new(&self.state, &session, &work_dir);
        let intents_ran = worker.run_all(&goal, 3).map_err(RomaError::from)?;
        Ok(json::o(vec![
            ("task_id", json::n(task.id as f64)),
            ("intents_added", json::n(intents_added as f64)),
            ("intents_ran", json::n(intents_ran as f64)),
        ]))
    }

    fn work_dir_of(&self, task: &super::store::TaskRow) -> String {
        let dir = std::env::temp_dir()
            .join("roma-engine")
            .join(format!("task-{}", task.id));
        let _ = std::fs::create_dir_all(&dir);
        dir.to_string_lossy().into_owned()
    }
}
