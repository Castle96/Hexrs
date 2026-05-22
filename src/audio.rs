use crate::{dsp::{DspEngine, DspParams}, AppState, Params};
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BuildStreamError, Device, Sample, SampleFormat, StreamConfig};
use crossbeam_channel::{bounded, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct AudioEngine {
    sender: Option<Sender<Vec<f32>>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self { sender: None }
    }

    pub fn run(&self, app_state: Arc<AppState>) -> Result<()> {
        let host = cpal::default_host();
        let input_device = host
            .default_input_device()
            .context("No default input audio device available")?;
        let output_device = host
            .default_output_device()
            .context("No default output audio device available")?;

        let input_config = input_device.default_input_config()?;
        let output_config = output_device.default_output_config()?;
        let sample_rate = output_config.sample_rate().0 as f32;
        let channels = output_config.channels() as usize;

        let (sender, receiver) = bounded::<Vec<f32>>(16);
        let _input_stream = build_input_stream(
            &input_device,
            &input_config.into(),
            sender,
            channels,
        )?;
        let _output_stream = build_output_stream(
            &output_device,
            &output_config.into(),
            receiver,
            app_state,
            sample_rate,
            channels,
        )?;

        loop {
            if !app_state.running.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }

        Ok(())
    }
}

fn build_input_stream(
    _device: &Device,
    config: &StreamConfig,
    sender: Sender<Vec<f32>>,
    channels: usize,
) -> Result<cpal::Stream, BuildStreamError> {
    match config.sample_format {
        SampleFormat::F32 => build_input_stream_inner::<f32>(_device, config, sender, channels),
        SampleFormat::I16 => build_input_stream_inner::<i16>(_device, config, sender, channels),
        SampleFormat::U16 => build_input_stream_inner::<u16>(_device, config, sender, channels),
    }
}

fn build_input_stream_inner<T>(
    device: &Device,
    config: &StreamConfig,
    sender: Sender<Vec<f32>>,
    channels: usize,
) -> Result<cpal::Stream, BuildStreamError>
where
    T: Sample,
{
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _| {
            let mut buffer = Vec::with_capacity(data.len());
            buffer.extend(data.iter().map(|s| s.to_f32()));
            let _ = sender.try_send(buffer);
        },
        move |err| eprintln!("Input stream error: {err}"),
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn build_output_stream(
    _device: &Device,
    config: &StreamConfig,
    receiver: Receiver<Vec<f32>>,
    app_state: Arc<AppState>,
    sample_rate: f32,
    channels: usize,
) -> Result<cpal::Stream, BuildStreamError> {
    match config.sample_format {
        SampleFormat::F32 => build_output_stream_inner::<f32>(_device, config, receiver, app_state, sample_rate, channels),
        SampleFormat::I16 => build_output_stream_inner::<i16>(_device, config, receiver, app_state, sample_rate, channels),
        SampleFormat::U16 => build_output_stream_inner::<u16>(_device, config, receiver, app_state, sample_rate, channels),
    }
}

fn build_output_stream_inner<T>(
    device: &Device,
    config: &StreamConfig,
    receiver: Receiver<Vec<f32>>,
    app_state: Arc<AppState>,
    sample_rate: f32,
    channels: usize,
) -> Result<cpal::Stream, BuildStreamError>
where
    T: Sample,
{
    let mut dsp_engine = DspEngine::new(sample_rate);
    let mut tone_phase = 0.0_f32;
    let stream = device.build_output_stream(
        config,
        move |output: &mut [T], _| {
            let params = app_state.params.lock().clone();
            let dsp_params = DspParams::from(&params);
            let use_test_tone = app_state.test_tone.load(std::sync::atomic::Ordering::SeqCst);
            let mut source = receiver.try_recv().unwrap_or_default();

            for frame in output.chunks_mut(channels) {
                let sample = if use_test_tone {
                    generate_test_tone(&mut tone_phase, sample_rate)
                } else if !source.is_empty() {
                    source.remove(0)
                } else {
                    0.0
                };
                let processed = dsp_engine.process(sample, &dsp_params);
                for sample_out in frame.iter_mut() {
                    *sample_out = Sample::from(&processed);
                }
            }
        },
        move |err| eprintln!("Output stream error: {err}"),
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn generate_test_tone(phase: &mut f32, sample_rate: f32) -> f32 {
    const FREQUENCY: f32 = 41.2; // low heavy string tone similar to Korn's drop tuning
    const TWO_PI: f32 = std::f32::consts::PI * 2.0;
    let increment = TWO_PI * FREQUENCY / sample_rate;
    *phase += increment;
    if *phase > TWO_PI {
        *phase -= TWO_PI;
    }

    let sine = (*phase).sin();
    let harmonic = (2.0 * *phase).sin() * 0.18;
    let shaped = (sine + harmonic).tanh();
    shaped * 0.85
}
