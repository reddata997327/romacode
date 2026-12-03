//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/audio.ts`.
//!
//! Lazily-created audio engine plus a per-file sound cache. The backend is
//! host-owned (the original delegates to `Audio` from `@opentui/core`); the
//! loader, cache, play handles and dispose lifecycle mirror the original.
//!
// Original imports (mapped to crate modules):
//   import { Audio, type AudioErrorContext, type AudioPlayOptions, type AudioSound } from "@opentui/core"
//   import { readFile } from "node:fs/promises"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;

/// `AudioSound` - decoded sound bytes with their handle id.
#[derive(Debug, Clone)]
pub struct AudioSound {
    pub bytes: Vec<u8>,
}

/// `AudioPlayOptions` - volume clamps to 0..1 at the attention layer.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioPlayOptions {
    pub volume: Option<f32>,
}

/// `AudioErrorContext` - the debug log payload the original forwards.
#[derive(Debug, Clone, Copy)]
pub enum AudioErrorContext {
    Create,
    Load,
    Play,
    Dispose,
}

/// The backend boundary. The host binds a real output device; without one the
/// engine reports "unavailable" exactly like a failed `Audio.create()`.
pub trait AudioBackend {
    fn start(&mut self) -> bool;
    fn is_started(&self) -> bool;
    fn load_sound(&mut self, bytes: Vec<u8>) -> Option<AudioSound>;
    fn play(&mut self, sound: &AudioSound, options: Option<AudioPlayOptions>) -> Option<u64>;
    fn dispose(&mut self);
}

/// Built-in backend: `Audio.create({ autoStart: false })` on hosts without an
/// audio device - loads and starts succeed, playback yields no handle.
#[derive(Debug, Default)]
pub struct NullBackend {
    started: bool,
}

impl AudioBackend for NullBackend {
    fn start(&mut self) -> bool {
        self.started = true;
        true
    }
    fn is_started(&self) -> bool {
        self.started
    }
    fn load_sound(&mut self, bytes: Vec<u8>) -> Option<AudioSound> {
        Some(AudioSound { bytes })
    }
    fn play(&mut self, _sound: &AudioSound, _options: Option<AudioPlayOptions>) -> Option<u64> {
        None
    }
    fn dispose(&mut self) {
        self.started = false;
    }
}

/// The `Audio` engine object.
pub struct AudioEngine {
    pub backend: Box<dyn AudioBackend>,
}

impl AudioEngine {
    /// `Audio.create({ autoStart: false })` equivalent.
    pub fn create() -> AudioEngine {
        AudioEngine { backend: Box::new(NullBackend::default()) }
    }

    pub fn is_started(&self) -> bool {
        self.backend.is_started()
    }

    pub fn start(&mut self) -> bool {
        self.backend.start()
    }

    pub fn load_sound(&mut self, bytes: Vec<u8>) -> Option<AudioSound> {
        self.backend.load_sound(bytes)
    }

    pub fn play(&mut self, sound: &AudioSound, options: Option<AudioPlayOptions>) -> Option<u64> {
        self.backend.play(sound, options)
    }

    pub fn dispose(&mut self) {
        self.backend.dispose();
    }
}

/// Module state: `audio: Audio | null | undefined` plus the `sounds` map.
/// `Slot::Failed` models a sticky failed creation, `Slot::Uninitialized` the
/// "not attempted yet" `undefined`.
enum Slot {
    Uninitialized,
    Failed,
    Live(AudioEngine),
}

struct AudioModule {
    slot: Slot,
    sounds: HashMap<String, Option<AudioSound>>,
}

std::thread_local! {
    static AUDIO: std::cell::RefCell<AudioModule> = std::cell::RefCell::new(AudioModule {
        slot: Slot::Uninitialized,
        sounds: HashMap::new(),
    });
}

/// `getAudio()` - lazily creates the engine; a failed creation stays sticky
/// and every subsequent call returns `None` (like `audio = null`).
fn with_engine<T>(task: impl FnOnce(&mut AudioEngine) -> T) -> Option<T> {
    AUDIO.with(|cell| {
        let mut module = cell.borrow_mut();
        if matches!(module.slot, Slot::Uninitialized) {
            module.slot = Slot::Live(AudioEngine::create());
        }
        match &mut module.slot {
            Slot::Live(engine) => Some(task(engine)),
            _ => None,
        }
    })
}

/// `loadSoundFile(file)` - cached per path; failures resolve to `None`.
pub fn loadSoundFile(file: &str) -> Option<AudioSound> {
    if let Some(cached) = AUDIO.with(|cell| cell.borrow().sounds.get(file).cloned()) {
        return cached.flatten();
    }
    let loaded = std::fs::read(file).ok().and_then(|bytes| with_engine(|engine| engine.load_sound(bytes)));
    AUDIO.with(|cell| {
        cell.borrow_mut().sounds.insert(file.to_string(), loaded.clone());
    });
    loaded
}

/// `play(sound, options)` - starts the engine on demand.
pub fn play(sound: &AudioSound, options: Option<AudioPlayOptions>) -> Option<u64> {
    with_engine(|engine| {
        if !engine.is_started() && !engine.start() {
            return None;
        }
        engine.play(sound, options)
    })
    .flatten()
}

/// `dispose()` - drops the engine and clears the sound cache.
pub fn dispose() {
    AUDIO.with(|cell| {
        let mut module = cell.borrow_mut();
        if let Slot::Live(engine) = &mut module.slot {
            engine.dispose();
        }
        module.slot = Slot::Uninitialized;
        module.sounds.clear();
    });
}
