use crate::AppState;
use crossterm::cursor::MoveTo;
use crossterm::event::{poll, read, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use std::io::{stdout, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub fn run_ui(state: Arc<AppState>) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut last_draw = Instant::now();

    while state.running.load(std::sync::atomic::Ordering::SeqCst) {
        if poll(Duration::from_millis(80))? {
            if let Event::Key(event) = read()? {
                match event.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        state.running.store(false, std::sync::atomic::Ordering::SeqCst);
                    }
                    KeyCode::Char('1') => adjust(&state, |p| p.gain = (p.gain - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('2') => adjust(&state, |p| p.gain = (p.gain + 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('3') => adjust(&state, |p| p.drive = (p.drive - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('4') => adjust(&state, |p| p.drive = (p.drive + 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('5') => adjust(&state, |p| p.bass = (p.bass - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('6') => adjust(&state, |p| p.bass = (p.bass + 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('7') => adjust(&state, |p| p.mid = (p.mid - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('8') => adjust(&state, |p| p.mid = (p.mid + 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('9') => adjust(&state, |p| p.treble = (p.treble - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('0') => adjust(&state, |p| p.treble = (p.treble + 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('-') => adjust(&state, |p| p.presence = (p.presence - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('=') => adjust(&state, |p| p.presence = (p.presence + 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char('[') => adjust(&state, |p| p.output = (p.output - 0.05).clamp(0.0, 1.0)),
                    KeyCode::Char(']') => adjust(&state, |p| p.output = (p.output + 0.05).clamp(0.0, 1.0)),
                    KeyCode::F(1) => {
                        if event.modifiers.contains(KeyModifiers::SHIFT) {
                            state.save_preset(0);
                        } else {
                            state.load_preset(0);
                        }
                    }
                    KeyCode::F(2) => {
                        if event.modifiers.contains(KeyModifiers::SHIFT) {
                            state.save_preset(1);
                        } else {
                            state.load_preset(1);
                        }
                    }
                    KeyCode::F(3) => {
                        if event.modifiers.contains(KeyModifiers::SHIFT) {
                            state.save_preset(2);
                        } else {
                            state.load_preset(2);
                        }
                    }
                    KeyCode::Char('t') => {
                        state.toggle_test_tone();
                    }
                    KeyCode::Char('k') => {
                        state.load_korn_preset();
                    }
                    _ => {}
                }
            }
        }

        if last_draw.elapsed() >= Duration::from_millis(80) {
            draw(&mut stdout, &state)?;
            last_draw = Instant::now();
        }
    }

    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

fn adjust(state: &Arc<AppState>, update: impl FnOnce(&mut crate::Params)) {
    let mut params = state.params.lock();
    update(&mut params);
}

fn draw(stdout: &mut impl Write, state: &Arc<AppState>) -> anyhow::Result<()> {
    let params = state.params.lock();
    execute!(stdout, Clear(ClearType::All), MoveTo(0, 0))?;
    writeln!(stdout, "Hexrs — realtime metal amp simulator")?;
    writeln!(stdout, "========================================")?;
    writeln!(stdout, "Gain     : {:+.2}  [1/2]", params.gain)?;
    writeln!(stdout, "Drive    : {:+.2}  [3/4]", params.drive)?;
    writeln!(stdout, "Bass     : {:+.2}  [5/6]", params.bass)?;
    writeln!(stdout, "Mid      : {:+.2}  [7/8]", params.mid)?;
    writeln!(stdout, "Treble   : {:+.2}  [9/0]", params.treble)?;
    writeln!(stdout, "Presence : {:+.2}  [-/=]", params.presence)?;
    writeln!(stdout, "Output   : {:+.2}  [[/]]", params.output)?;
    writeln!(stdout, "")?;
    let presets = state.presets.lock();
    for (index, slot) in presets.slots.iter().enumerate() {
        let status = if slot.is_some() { "saved" } else { "empty" };
        writeln!(stdout, "Preset {} : {}  [F{} load, Shift+F{} save]", index + 1, status, index + 1, index + 1)?;
    }
    writeln!(stdout, "Test tone: {}  [t toggle]", if state.is_test_tone_enabled() { "on" } else { "off" })?;
    writeln!(stdout, "Korn tone preset: [k] load")?;
    writeln!(stdout, "")?;
    writeln!(stdout, "Realtime audio path: default input -> amp model -> default output")?;
    writeln!(stdout, "Press q or Esc to quit.")?;
    stdout.flush()?;
    Ok(())
}
