// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M423 Long Delay (DSP (Digital Signal Processing) audit 2026-12-13, issue XTM.WBSps.ca#128; was DLY-60): stadium
//! delay towers set in metres or feet, the fractional alignment of two microphones, a programme delay up to 60 seconds
//! with DUMP for a call-in show.
//!
//! The M423K (Plugin-Core `inserts/src/delay.rs`) grown up: up to four taps, each 0 … 60 seconds and LEVEL (−60
//! decibels = OFF … +6 decibels), summed; each tap read between the samples by a third-order Lagrange interpolator (four
//! samples, exact at whole samples), so 0.5 sample is 0.5 sample. The ring is in memory, as long as the longest tap
//! needs (the CLD (Crazy Long Delay) keeps the hours on disk; a minute fits in memory: 60 seconds × 48 kilohertz × 4
//! bytes = 11 megabytes a channel).
//!
//! Distance: the time as metres and feet at the temperature (`TEMP`, °C): speed = 343 · √((273.15 + temperature) / 293.15) metres a
//! second, the venues' 343 metres a second (`PLACE.STAGE.WBSps.ca/rust/venues/src/pan.rs` `SOUND_MS`) at 20 °C.
//!
//! DUMP (an action): every tap's delay drops by the shortest tap's at once, within the block (the shortest goes to 0:
//! what was held back is gone, the caller's words never aired); then the delay rebuilds, the read 2 percent slower than
//! the write (`DUMP_SPEED`: 0.02 seconds more delay each second) until each tap is back at its time; the REBUILD lamp is
//! lit till then. A change of TIME outside a rebuild jumps, as the M423K's.
//!
//! Settings: `insert`, `sel` (the selected tap, the one the TIME / LEVEL keys work on, 1 … 4), `ms` and `level_db` (the
//! selected tap's), `ms1` … `ms4`, `level1_db` … `level4_db` (every tap's, for a save), `temp_c` (−20 … 50), `dump` (an
//! action), read only: `samples`, `metres`, `feet` (the selected tap's), `rebuild` (true while rebuilding).

use serde_json::{json, Map, Value};

/// The most taps. Why: the audit's "1 … 4 taps".
pub const TAPS: usize = 4;
/// The longest delay, milliseconds. Why: the audit's "0 … 60 s" (a programme delay; the CLD does the hours).
pub const LONGEST_MILLISECONDS: f64 = 60_000.0;
/// A tap at or below this level is off, decibels. Why: the LEVEL knob's bottom is OFF.
pub const OFF_DECIBELS: f64 = -60.0;
/// The highest tap level, decibels.
pub const HIGHEST_DECIBELS: f64 = 6.0;
/// The speed of sound at 20 °C, metres a second. Why: the venues' `SOUND_MS`.
pub const SOUND_SPEED_AT_20_CELSIUS: f64 = 343.0;
/// The delay gained per second of a rebuild, seconds a second (the read 2 percent slower than the write). Why: the
/// audit's "rebuilds at ≤ 2 % speed change".
pub const DUMP_SPEED: f64 = 0.02;
/// Feet in a metre.
const FEET_PER_METRE: f64 = 3.280_839_9;

/// Gives the speed of sound at `celsius` °C, metres a second. Why: a delay tower's distance depends on the air's
/// temperature.
pub fn sound_speed(celsius: f64) -> f64 {
    SOUND_SPEED_AT_20_CELSIUS * ((273.15 + celsius) / 293.15).sqrt()
}

/// Gives the four third-order Lagrange weights for reading `position` (0 … 3) samples after the first of four.
///
/// Why: the fractional read; at a whole `position` one weight is 1 and the others 0 (exact).
pub fn lagrange(position: f64) -> [f64; 4] {
    let mut weights = [1.0f64; 4];
    for (point, weight) in weights.iter_mut().enumerate() {
        for other in 0..4 {
            if other != point {
                *weight *= (position - other as f64) / (point as f64 - other as f64);
            }
        }
    }
    weights
}

/// One tap: its time (milliseconds), level (decibels), and its delay now in samples (below the time while it
/// rebuilds).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tap {
    milliseconds: f64,
    level_decibels: f64,
    now: f64,
}

/// The M423: the taps, the ring of every channel and the write count.
pub struct LongDelay {
    insert: bool,
    taps: [Tap; TAPS],
    selected: usize,
    temperature_celsius: f64,
    rate: u32,
    rings: Vec<Vec<f32>>,
    mask: usize,
    /// Samples written so far (the ring's write place is `written & mask`).
    written: usize,
    /// DUMP pressed: done at the next block.
    dump: bool,
}

impl Default for LongDelay {
    fn default() -> Self {
        LongDelay::new()
    }
}

/// Reads a number in `lowest … highest`. Why: every insert refuses a value out of its range.
fn number(name: &str, value: &Value, lowest: f64, highest: f64) -> Result<f64, String> {
    let number = value.as_f64().ok_or_else(|| format!("{name} must be a number"))?;
    if !(lowest..=highest).contains(&number) {
        return Err(format!("{name} {number} is outside {lowest} … {highest}"));
    }
    Ok(number)
}
/// Reads a flag. Why: the keys are true / false.
fn flag(name: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{name} must be true or false"))
}

impl LongDelay {
    /// Tap 1 at 100 milliseconds and 0 decibels, the others OFF; 20 °C; IN. Why: the M423K's default, one tap.
    pub fn new() -> LongDelay {
        let off = Tap { milliseconds: 0.0, level_decibels: OFF_DECIBELS, now: 0.0 };
        LongDelay {
            insert: true, taps: [Tap { milliseconds: 100.0, level_decibels: 0.0, now: -1.0 }, off, off, off], selected: 1,
            temperature_celsius: 20.0, rate: 0, rings: Vec::new(), mask: 0, written: 0, dump: false,
        }
    }

    /// Gives tap `tap`'s time in samples at the rate now. Why: the target of its delay.
    fn target(&self, tap: usize) -> f64 {
        self.taps[tap].milliseconds * self.rate as f64 / 1000.0
    }
    /// Gives whether tap `tap` sounds. Why: tap 1 always reads (OFF: silence), the others only above OFF.
    fn on(&self, tap: usize) -> bool {
        self.taps[tap].level_decibels > OFF_DECIBELS
    }
    /// Gives true while a tap is below its time (after a DUMP). Why: the REBUILD lamp.
    pub fn rebuilding(&self) -> bool {
        self.rate > 0 && (0..TAPS).any(|tap| self.on(tap) && self.taps[tap].now >= 0.0 && self.taps[tap].now < self.target(tap) - 1e-9)
    }

    /// Makes the rings long enough for the longest tap. Why: a minute of 64 channels is 737 megabytes: only what is used.
    fn size(&mut self, channel_count: usize) {
        let longest = (0..TAPS).filter(|&tap| self.on(tap)).map(|tap| self.target(tap)).fold(0.0, f64::max);
        let need = (longest.ceil() as usize + 4).next_power_of_two();
        if self.rings.len() != channel_count || need > self.mask + 1 {
            // Longer (or new channels): a new ring, silent (the history is lost; the time jumped anyway).
            let length = need.max(self.mask + 1).max(1024);
            self.rings = vec![vec![0.0; length]; channel_count];
            self.mask = length - 1;
        }
    }

    /// Runs one block: each channel written into its ring, then the taps read back between the samples and summed.
    ///
    /// Why: the Tap's rack worker and the browser's WebAssembly call it for each block.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        if sample_rate != self.rate {
            self.rate = sample_rate;
            self.rings.clear();
            for tap in 0..TAPS {
                self.taps[tap].now = self.target(tap);
            }
        }
        // A tap with no delay yet (new) or a TIME changed outside a rebuild: it jumps there; while rebuilding it may
        // only shorten.
        for tap in 0..TAPS {
            let target = self.target(tap);
            if self.taps[tap].now < 0.0 { self.taps[tap].now = target; }
            if self.taps[tap].now > target { self.taps[tap].now = target; }
        }
        if !self.rebuilding() {
            for tap in 0..TAPS { self.taps[tap].now = self.target(tap); }
        }
        if self.dump {
            self.dump = false;
            let shortest = (0..TAPS).filter(|&tap| self.on(tap)).map(|tap| self.taps[tap].now).fold(f64::INFINITY, f64::min);
            if shortest.is_finite() {
                for tap in 0..TAPS { self.taps[tap].now = (self.taps[tap].now - shortest).max(0.0); }
            }
        }
        self.size(channels.len());
        if !self.insert {
            // OUT: straight through, the ring still filled so IN comes back with its delay.
            for (channel_index, channel) in channels.iter().enumerate() {
                for (frame, &sample) in channel.iter().enumerate() { self.rings[channel_index][(self.written + frame) & self.mask] = sample; }
            }
            self.written += channels[0].len();
            return;
        }
        let gains: Vec<(usize, f64)> = (0..TAPS).filter(|&tap| self.on(tap) || tap == 0).map(|tap| (tap, if self.on(tap) { 10f64.powf(self.taps[tap].level_decibels / 20.0) } else { 0.0 })).collect();
        let step = DUMP_SPEED;
        let frames = channels[0].len();
        let targets: Vec<f64> = (0..TAPS).map(|tap| self.target(tap)).collect();
        let mask = self.mask;
        for frame in 0..frames {
            let write_place = self.written + frame;
            // the delays of this sample (a rebuild adds 2 percent of a sample each sample)
            let mut reads = [(0usize, [0.0f64; 4], 0.0f64); TAPS];
            for (read_index, &(tap, gain)) in gains.iter().enumerate() {
                let delay = self.taps[tap].now;
                let base = if delay >= 1.0 { delay.floor() as usize - 1 } else { 0 };
                reads[read_index] = (base, lagrange(delay - base as f64), gain);
                if delay < targets[tap] { self.taps[tap].now = (delay + step).min(targets[tap]); }
            }
            for (channel_index, channel) in channels.iter_mut().enumerate() {
                let ring = &mut self.rings[channel_index];
                ring[write_place & mask] = channel[frame];
                let mut output = 0.0f64;
                for &(base, weights, gain) in reads.iter().take(gains.len()) {
                    if gain == 0.0 { continue; }
                    let at = write_place.wrapping_sub(base);
                    let read = weights[0] * ring[at & mask] as f64 + weights[1] * ring[at.wrapping_sub(1) & mask] as f64
                        + weights[2] * ring[at.wrapping_sub(2) & mask] as f64 + weights[3] * ring[at.wrapping_sub(3) & mask] as f64;
                    output += gain * read;
                }
                channel[frame] = output as f32;
            }
        }
        self.written += frames;
    }

    /// Gives the settings. Why: the Tap's API (Application Programming Interface), racks.json and the face.
    pub fn settings(&self) -> Value {
        let tap = self.taps[self.selected - 1];
        let metres = tap.milliseconds / 1000.0 * sound_speed(self.temperature_celsius);
        let mut settings = json!({
            "insert": self.insert, "sel": self.selected, "ms": tap.milliseconds, "level_db": tap.level_decibels, "temp_c": self.temperature_celsius, "dump": false,
            // before the first block (no rate yet) the samples are read at 48 kilohertz
            "samples": (tap.milliseconds * if self.rate > 0 { self.rate } else { 48_000 } as f64 / 1000.0 * 100.0).round() / 100.0,
            "metres": (metres * 100.0).round() / 100.0, "feet": (metres * FEET_PER_METRE * 10.0).round() / 10.0, "rebuild": self.rebuilding(),
        });
        for tap_index in 0..TAPS {
            settings[format!("ms{}", tap_index + 1)] = json!(self.taps[tap_index].milliseconds);
            settings[format!("level{}_db", tap_index + 1)] = json!(self.taps[tap_index].level_decibels);
        }
        settings
    }

    /// Changes settings; all checked first (a bad value changes nothing). `sel` first, then every tap's own, then the
    /// selected tap's TIME / LEVEL. Why: a load sets the whole saved map at once.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut taps = self.taps;
        let (mut insert, mut selected, mut temperature, mut dump) = (self.insert, self.selected, self.temperature_celsius, false);
        if let Some(value) = changes.get("sel") { selected = number("sel", value, 1.0, TAPS as f64)?.round() as usize; }
        for tap in 0..TAPS {
            if let Some(value) = changes.get(&format!("ms{}", tap + 1)) { taps[tap].milliseconds = number("ms", value, 0.0, LONGEST_MILLISECONDS)?; }
            if let Some(value) = changes.get(&format!("level{}_db", tap + 1)) { taps[tap].level_decibels = number("level_db", value, OFF_DECIBELS, HIGHEST_DECIBELS)?; }
        }
        for (name, value) in changes {
            match name.as_str() {
                "insert" => insert = flag(name, value)?,
                "ms" => taps[selected - 1].milliseconds = number(name, value, 0.0, LONGEST_MILLISECONDS)?,
                "level_db" => taps[selected - 1].level_decibels = number(name, value, OFF_DECIBELS, HIGHEST_DECIBELS)?,
                "temp_c" => temperature = number(name, value, -20.0, 50.0)?,
                "dump" => dump = flag(name, value)?,
                "sel" | "samples" | "metres" | "feet" | "rebuild" => {}
                _ if name.starts_with("ms") || name.starts_with("level") => {}
                _ => return Err(format!("M423 has no control '{name}'")),
            }
        }
        self.taps = taps;
        self.insert = insert;
        self.selected = selected;
        self.temperature_celsius = temperature;
        if dump { self.dump = true; }
        Ok(())
    }

    /// Gives the meters. Why: IN and REBUILD lamps, each tap's delay now in samples.
    pub fn meters(&self) -> Value {
        json!({"lamp": self.insert, "rebuild": self.rebuilding() || self.dump,
               "now": (0..TAPS).map(|tap| (self.taps[tap].now.max(0.0) * 100.0).round() / 100.0).collect::<Vec<_>>()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn set(delay: &mut LongDelay, settings: Value) {
        delay.set(settings.as_object().unwrap()).unwrap();
    }
    /// Runs `input` (mono) through in blocks of `block`; gives the output.
    fn run(delay: &mut LongDelay, input: &[f32], block: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(input.len());
        for chunk in input.chunks(block) {
            let mut samples = chunk.to_vec();
            delay.process(RATE, &mut [&mut samples]);
            out.extend(samples);
        }
        out
    }
    fn impulse(length: usize) -> Vec<f32> {
        let mut samples = vec![0.0; length];
        samples[0] = 1.0;
        samples
    }

    #[test]
    fn lagrange_weights_are_the_analytic_ones() {
        // Golden (third-order Lagrange, Laakso and others 1996): half a sample after the second of four (position 1.5)
        // the symmetric −1/16, 9/16, 9/16, −1/16; at position 0.5: 5/16, 15/16, −5/16, 1/16; whole positions: exact.
        let close = |first: [f64; 4], second: [f64; 4]| first.iter().zip(second).all(|(left, right)| (left - right).abs() < 1e-12);
        assert!(close(lagrange(1.5), [-0.0625, 0.5625, 0.5625, -0.0625]));
        assert!(close(lagrange(0.5), [0.3125, 0.9375, -0.3125, 0.0625]));
        assert!(close(lagrange(2.0), [0.0, 0.0, 1.0, 0.0]));
        for position in [0.0, 0.3, 1.25, 2.7] {
            assert!((lagrange(position).iter().sum::<f64>() - 1.0).abs() < 1e-12, "DC gain 1 at {position}");
        }
    }

    #[test]
    fn a_half_sample_delay_matches_the_analytic_response() {
        // 0.5 sample (0.5 / 48 milliseconds): the impulse response is the Lagrange weights at position 0.5; its phase
        // delay at 1 kilohertz is 0.5 sample within 0.1 percent, its gain there within 0.001 decibels of 1 (the ideal
        // e^(−jω·0.5)).
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 0.5 / 48.0}));
        let output = run(&mut delay, &impulse(64), 64);
        let want = lagrange(0.5);
        for index in 0..4 { assert!((output[index] as f64 - want[index]).abs() < 1e-6, "h[{index}] {} vs {}", output[index], want[index]); }
        assert!(output[4..].iter().all(|&sample| sample == 0.0));
        let angular = 2.0 * std::f64::consts::PI * 1000.0 / RATE as f64;
        let (real, imaginary) = (0..4).fold((0.0, 0.0), |(real, imaginary), index| {
            (real + output[index] as f64 * (angular * index as f64).cos(), imaginary - output[index] as f64 * (angular * index as f64).sin())
        });
        let phase_delay = -imaginary.atan2(real) / angular;
        assert!((phase_delay - 0.5).abs() < 0.0005, "phase delay {phase_delay}");
        assert!((20.0 * (real * real + imaginary * imaginary).sqrt().log10()).abs() < 0.001);
        // 1.5 samples, the symmetric case: the impulse is the four weights starting one sample late.
        let mut second_delay = LongDelay::new();
        set(&mut second_delay, json!({"ms": 1.5 / 48.0}));
        let output = run(&mut second_delay, &impulse(16), 16);
        assert!((output[0] as f64 + 0.0625).abs() < 1e-6 && (output[1] as f64 - 0.5625).abs() < 1e-6 && (output[2] as f64 - 0.5625).abs() < 1e-6);
    }

    #[test]
    fn whole_samples_and_long_times_are_exact() {
        // 10 milliseconds at 48 kilohertz: the impulse at sample 480 exactly; 60 seconds: at sample 2 880 000.
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 10.0}));
        let output = run(&mut delay, &impulse(1024), 128);
        assert_eq!(output.iter().position(|&sample| sample != 0.0), Some(480));
        assert_eq!(output[480], 1.0);
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": LONGEST_MILLISECONDS}));
        let output = run(&mut delay, &impulse(2_880_100), 4096);
        assert_eq!(output.iter().position(|&sample| sample != 0.0), Some(2_880_000));
    }

    #[test]
    fn four_taps_sum_at_their_levels() {
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms1": 1.0, "level1_db": 0.0, "ms2": 2.0, "level2_db": -6.0, "ms3": 3.0, "level3_db": OFF_DECIBELS, "ms4": 4.0, "level4_db": 6.0}));
        let output = run(&mut delay, &impulse(400), 100);
        assert_eq!(output[48], 1.0);
        assert!((output[96] as f64 - 10f64.powf(-6.0 / 20.0)).abs() < 1e-6);
        assert_eq!(output[144], 0.0);
        assert!((output[192] as f64 - 10f64.powf(6.0 / 20.0)).abs() < 1e-5);
        assert_eq!(output.iter().filter(|&&sample| sample != 0.0).count(), 3);
    }

    #[test]
    fn dump_removes_the_delay_within_one_block_and_rebuilds_at_2_percent() {
        // Golden: 2 seconds of delay on a ramp signal; DUMP: the very next block is the input itself (0 delay); after
        // 1 second of rebuild the delay is 0.02 seconds (960 samples), the REBUILD lamp lit; 100 seconds later it is
        // back at 2 seconds, lamp out.
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 2000.0}));
        let ramp: Vec<f32> = (0..3 * RATE as usize).map(|index| (index % 1000) as f32 / 1000.0).collect();
        run(&mut delay, &ramp, 256);
        set(&mut delay, json!({"dump": true}));
        let block: Vec<f32> = (0..256).map(|index| 0.25 + index as f32 / 1000.0).collect();
        let output = run(&mut delay, &block, 256);
        assert!((output[0] - block[0]).abs() < 1e-6, "the first sample after DUMP is live: {} vs {}", output[0], block[0]);
        assert!(delay.rebuilding());
        assert_eq!(delay.meters()["rebuild"], json!(true));
        run(&mut delay, &vec![0.0; RATE as usize - 256], 256);
        let now = delay.meters()["now"][0].as_f64().unwrap();
        assert!((now - 0.02 * RATE as f64).abs() < 1.0, "after 1 s: {now} samples");
        run(&mut delay, &vec![0.0; 100 * RATE as usize], 4096);
        assert!(!delay.rebuilding());
        assert_eq!(delay.meters()["now"][0], json!(2.0 * RATE as f64));
    }

    #[test]
    fn distance_at_a_temperature() {
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 100.0}));
        assert_eq!(delay.settings()["metres"], json!(34.3));
        set(&mut delay, json!({"temp_c": 0.0}));
        let metres = delay.settings()["metres"].as_f64().unwrap();
        assert!((metres - 33.11).abs() < 0.01, "0 °C: {metres}");
        assert_eq!(delay.settings()["feet"], json!(((metres * FEET_PER_METRE) * 10.0).round() / 10.0));
    }

    #[test]
    fn settings_round_trip_and_bad_values_change_nothing() {
        let mut original = LongDelay::new();
        set(&mut original, json!({"sel": 3, "ms": 1234.5, "level_db": -3.0}));
        set(&mut original, json!({"sel": 2, "temp_c": 30.0}));
        let settings = original.settings();
        let mut copy = LongDelay::new();
        copy.set(settings.as_object().unwrap()).unwrap();
        assert_eq!(copy.settings(), settings);
        assert!(copy.set(json!({"ms": 60001.0}).as_object().unwrap()).is_err());
        assert!(copy.set(json!({"sel": 5}).as_object().unwrap()).is_err());
        assert_eq!(copy.settings(), settings);
    }

    #[test]
    fn out_is_straight_through() {
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"insert": false}));
        let input: Vec<f32> = (0..500).map(|index| (index as f32 * 0.1).sin()).collect();
        assert_eq!(run(&mut delay, &input, 100), input);
    }
}
