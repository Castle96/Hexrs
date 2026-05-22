mod audio;
mod dsp;
mod presets;
mod ui;

use anyhow::Result;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use audio::AudioEngine;
use presets::Presets;
use ui::run_ui;

#[derive(Clone, Serialize, Deserialize)]
pub struct Params {
    pub gain: f32,
    pub drive: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub presence: f32,
    pub output: f32,
}

impl Params {
    pub fn korn() -> Self {
        Self {
            gain: 0.72,
            drive: 0.85,
            bass: 0.88,
            mid: 0.30,
            treble: 0.45,
            presence: 0.55,
            output: 0.78,
        }
    }
}

impl Default for Params {
    fn default() -> Self {
        Self {
            gain: 0.65,
            drive: 0.60,
            bass: 0.55,
            mid: 0.50,
            treble: 0.55,
            presence: 0.45,
            output: 0.75,
        }
    }
}

pub struct AppState {
    pub params: Mutex<Params>,
    pub presets: Mutex<Presets>,
    pub test_tone: AtomicBool,
    pub running: AtomicBool,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            params: Mutex::new(Params::default()),
            presets: Mutex::new(Presets::load()),
            test_tone: AtomicBool::new(false),
            running: AtomicBool::new(true),
        }
    }

    pub fn save_preset(&self, slot: usize) {
        if slot >= 3 {
            return;
        }

        let params = self.params.lock().clone();
        let mut presets = self.presets.lock();
        presets.slots[slot] = Some(params);
        let _ = presets.save();
    }

    pub fn load_preset(&self, slot: usize) {
        if slot >= 3 {
            return;
        }

        let presets = self.presets.lock();
        if let Some(preset) = &presets.slots[slot] {
            let mut params = self.params.lock();
            *params = preset.clone();
        }
    }

    pub fn load_korn_preset(&self) {
        let mut params = self.params.lock();
        *params = Params::korn();
    }

    pub fn toggle_test_tone(&self) {
        self.test_tone.fetch_xor(true, Ordering::SeqCst);
    }

    pub fn is_test_tone_enabled(&self) -> bool {
        self.test_tone.load(Ordering::SeqCst)
    }
}

fn main() -> Result<()> {
    let state = Arc::new(AppState::new());
    let audio_state = state.clone();

    let audio_handle = thread::spawn(move || {
        let engine = AudioEngine::new();
        if let Err(err) = engine.run(audio_state) {
            eprintln!("Audio engine error: {err}");
        }
    });

    run_ui(state.clone())?;
    state.running.store(false, Ordering::SeqCst);
    audio_handle.join().ok();
    Ok(())
}
