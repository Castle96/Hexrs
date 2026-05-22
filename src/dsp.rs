use std::f32::consts::PI;

#[derive(Clone)]
pub struct DspParams {
    pub gain: f32,
    pub drive: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub presence: f32,
    pub output: f32,
}

impl From<&crate::Params> for DspParams {
    fn from(params: &crate::Params) -> Self {
        Self {
            gain: params.gain * 2.4 + 0.6,
            drive: params.drive * 3.5 + 0.5,
            bass: params.bass * 1.4 - 0.7,
            mid: params.mid * 1.4 - 0.7,
            treble: params.treble * 1.4 - 0.7,
            presence: params.presence,
            output: params.output * 0.9,
        }
    }
}

pub struct DspEngine {
    low_filter: f32,
    high_filter: f32,
    prev_input: f32,
    cab_smooth: f32,
    sample_rate: f32,
}

impl DspEngine {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            low_filter: 0.0,
            high_filter: 0.0,
            prev_input: 0.0,
            cab_smooth: 0.0,
            sample_rate,
        }
    }

    pub fn process(&mut self, input: f32, params: &DspParams) -> f32 {
        let pre = input * params.gain;
        let saturated = self.soft_saturate(pre * params.drive);
        let tone = self.apply_tone_stack(saturated, params);
        let cab = self.apply_cab_sim(tone, params);
        cab * params.output
    }

    fn soft_saturate(&self, x: f32) -> f32 {
        let x = x.max(-5.0).min(5.0);
        (x * (1.0 + 0.2 * x.powi(2))).tanh()
    }

    fn apply_tone_stack(&mut self, sample: f32, params: &DspParams) -> f32 {
        let bass_cutoff = 120.0;
        let treble_cutoff = 5000.0;
        let bass_alpha = self.filter_alpha(bass_cutoff);
        let treble_alpha = self.filter_alpha(treble_cutoff);

        self.low_filter += bass_alpha * (sample - self.low_filter);
        self.high_filter += treble_alpha * ((sample - self.prev_input) - self.high_filter);

        let low = self.low_filter;
        let high = self.high_filter;
        let mid = sample - low - high;
        self.prev_input = sample;

        let bass_gain = 1.0 + params.bass * 0.8;
        let mid_gain = 1.0 + params.mid * 0.6;
        let treble_gain = 1.0 + params.treble * 0.7;

        low * bass_gain + mid * mid_gain + high * treble_gain
    }

    fn apply_cab_sim(&mut self, sample: f32, params: &DspParams) -> f32 {
        let tone = sample * 0.35 + self.low_filter * 0.22 + self.high_filter * 0.15;
        let presence = tone * (0.6 + params.presence * 0.3);
        self.cab_smooth += 0.03 * (presence - self.cab_smooth);
        self.cab_smooth
    }

    fn filter_alpha(&self, cutoff: f32) -> f32 {
        let omega = 2.0 * PI * cutoff / self.sample_rate;
        omega / (omega + 1.0)
    }
}
