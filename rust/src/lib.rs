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
//! second, the venues' 343 metres a second (`SUB MODULE - PLACE.STAGE.WBSps.ca/rust/venues/src/pan.rs` `SOUND_MS`) at 20 °C.
//!
//! DUMP (an action): every tap's delay drops by the shortest tap's at once, within the block (the shortest goes to 0:
//! what was held back is gone, the caller's words never aired: no tap reads a sample from before the DUMP again); then
//! the delay rebuilds by 0.02 seconds each second (`DUMP_SPEED`) until each tap is back at its time; the REBUILD lamp is
//! lit till then.
//!
//! A change of TIME is click free and keeps the pitch: the read crossfades over `SPLICE_FADE_SECONDS` from the old delay
//! to the new one (a change during a crossfade follows it). A longer TIME plays on at the old delay until the ring
//! holds enough sound for the new one (REBUILD lit), then crossfades: no silence and no hard edge.
//!
//! Pitch kept: the read runs at the rate of the write, and the delay grows by splices. Each splice goes back
//! `SHORTEST_SPLICE_SECONDS` … `LONGEST_SPLICE_SECONDS`, to the place that correlates best with what is playing (a whole
//! number of pitch periods of a voice), and crossfades there over `SPLICE_FADE_SECONDS`.
//!
//! COVER (`cover`, off by default): while a DUMP rebuilds, the output is the KEY input (the cover sound), silence when
//! there is none; the programme goes on into the ring, so the rebuild runs on underneath. The end of the rebuild fades
//! back over `SPLICE_FADE_SECONDS`.
//!
//! The one source of truth for an outside picture delay (XTM.WBSps.ca#282): the meters `programme_seconds` (the delay
//! the sound has now; null before the first block), `held_seconds` (the sound the ring holds), `dumps` (DUMP presses so
//! far), `covering` (a DUMP is rebuilding) and `blocks` (blocks processed: the sound runs while it moves).
//!
//! Settings: `insert`, `cover`, `sel` (the selected tap, the one the TIME / LEVEL keys work on, 1 … 4), `ms` and `level_db` (the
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
/// The delay gained per second of a rebuild, seconds a second (the programme runs 2 percent longer). Why: the audit's
/// "rebuilds at ≤ 2 % speed change".
pub const DUMP_SPEED: f64 = 0.02;
/// The shortest splice of a rebuild, seconds. Why: a shorter one would splice more often.
const SHORTEST_SPLICE_SECONDS: f64 = 0.005;
/// The longest splice of a rebuild, seconds. Why: one pitch period of a 50 hertz tone; longer is heard as an echo.
const LONGEST_SPLICE_SECONDS: f64 = 0.020;
/// The crossfade of a splice, and the stretch of sound compared to find its place, seconds.
const SPLICE_FADE_SECONDS: f64 = 0.010;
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

/// One tap: its time (milliseconds), level (decibels), its delay now in samples (below the time while it rebuilds), and
/// the splice of that rebuild.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tap {
    milliseconds: f64,
    level_decibels: f64,
    now: f64,
    /// Delay earned by the rebuild and not yet spliced in, samples.
    owed: f64,
    /// The delay the running crossfade comes from, samples.
    previous: f64,
    /// Samples of the running crossfade still to play (0: no crossfade).
    fade_left: usize,
    /// The delay is growing back after a DUMP (by splices); any other change of TIME crossfades.
    refilling: bool,
}

impl Tap {
    /// Puts the delay at `delay` samples at once, with no splice. Why: a new rate, a DUMP or a tap that is off.
    fn jump(&mut self, delay: f64) {
        self.now = delay;
        self.owed = 0.0;
        self.fade_left = 0;
        self.refilling = false;
    }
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
    /// The write count of the oldest sample the ring holds.
    history_start: usize,
    /// DUMP pressed: done at the next block.
    dump: bool,
    /// The write count at the last DUMP: no sample from before it is read again.
    dumped_at: usize,
    /// COVER: the KEY input goes out while a DUMP rebuilds.
    cover: bool,
    /// How much of the output is the cover now, 0 … 1.
    cover_share: f64,
    /// DUMP presses so far.
    dumps: u64,
    /// Blocks processed so far.
    blocks: u64,
    /// The channels of the last block (0: none yet).
    channel_count: usize,
    /// Why there are no rings ("": there are).
    problem: String,
    /// The ring length and the channels that were refused last. Why: a block with the same ones asks for no memory again.
    refused: Option<(usize, usize)>,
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

/// The most samples that the rings of all channels hold together: 2 gigabytes. That is a minute of 64 channels at 96
/// kilohertz.
pub const MOST_SAMPLES: usize = 1 << 29;

/// Gives why rings of `length` samples for `channel_count` channels cannot be made, or None when they can.
///
/// Why: a reservation that fails inside `vec!` ends the whole program that runs the module.
fn refusal(length: usize, channel_count: usize) -> Option<String> {
    let total = length.checked_mul(channel_count).filter(|total| *total <= MOST_SAMPLES);
    let can_be_reserved = total.is_some_and(|total| Vec::<f32>::new().try_reserve_exact(total).is_ok());
    (!can_be_reserved).then(|| format!("no memory for this TIME with {channel_count} channels at this sample rate: take a shorter one"))
}

impl LongDelay {
    /// Tap 1 at 100 milliseconds and 0 decibels, the others OFF; 20 °C; IN. Why: the M423K's default, one tap.
    pub fn new() -> LongDelay {
        let off = Tap { milliseconds: 0.0, level_decibels: OFF_DECIBELS, now: 0.0, owed: 0.0, previous: 0.0, fade_left: 0, refilling: false };
        LongDelay {
            insert: true, taps: [Tap { milliseconds: 100.0, level_decibels: 0.0, now: -1.0, ..off }, off, off, off], selected: 1,
            temperature_celsius: 20.0, rate: 0, rings: Vec::new(), mask: 0, written: 0, history_start: 0, dump: false, dumped_at: 0, cover: false,
            cover_share: 0.0, dumps: 0, blocks: 0, channel_count: 0, problem: String::new(), refused: None,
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

    /// Gives true while a DUMP is rebuilding (a longer TIME waiting for sound is not one). Why: the cover.
    pub fn covering(&self) -> bool {
        self.dump || (self.insert && (0..TAPS).any(|tap| self.on(tap) && self.taps[tap].refilling))
    }

    /// Gives the delay the programme has now, seconds: that of the shortest tap that sounds (what DUMP removes), 0 when
    /// OUT or with a DUMP waiting; None before the first block. Why: an outside picture delay follows it.
    pub fn programme_seconds(&self) -> Option<f64> {
        if self.rate == 0 {
            return None;
        }
        if !self.insert || self.dump {
            return Some(0.0);
        }
        let shortest = (0..TAPS).filter(|&tap| self.on(tap)).map(|tap| self.taps[tap].now).fold(f64::INFINITY, f64::min);
        let shortest = if shortest.is_finite() { shortest } else { self.taps[0].now };
        Some(shortest.max(0.0) / self.rate as f64)
    }

    /// Gives how long a ring must be for the longest tap that sounds.
    fn needed_length(&self) -> usize {
        let longest = (0..TAPS).filter(|&tap| self.on(tap)).map(|tap| self.target(tap)).fold(0.0, f64::max);
        // the splice search looks one comparison stretch beyond the longest delay
        (longest.ceil() as usize + self.samples_in(SPLICE_FADE_SECONDS) + 4).next_power_of_two().max(1024)
    }

    /// Makes the rings long enough for the longest tap. Gives false, and there are no rings, when there is no memory for
    /// them. Why: a minute of 64 channels is 737 megabytes: only what is used.
    fn size(&mut self, channel_count: usize) -> bool {
        self.channel_count = channel_count;
        let need = self.needed_length();
        if self.refused == Some((need, channel_count)) {
            return false;
        }
        if self.rings.len() != channel_count || need > self.mask + 1 {
            if let Some(problem) = refusal(need, channel_count) {
                self.rings.clear();
                self.problem = problem;
                self.refused = Some((need, channel_count));
                return false;
            }
        }
        self.problem.clear();
        self.refused = None;
        if self.rings.len() != channel_count {
            // New channels: a new ring, with no history.
            self.rings = vec![vec![0.0; need]; channel_count];
            self.mask = need - 1;
            self.history_start = self.written;
        } else if need > self.mask + 1 {
            // Longer: a longer ring that keeps every sample the old one held.
            let kept = (self.mask + 1).min(self.written - self.history_start);
            let mut rings = vec![vec![0.0; need]; channel_count];
            for (ring, old) in rings.iter_mut().zip(&self.rings) {
                for place in self.written - kept..self.written {
                    ring[place & (need - 1)] = old[place & self.mask];
                }
            }
            self.rings = rings;
            self.mask = need - 1;
            self.history_start = self.written - kept;
        }
        true
    }

    /// Gives whether the ring holds (and may still air) the sound `delay` samples before `write_place`.
    fn reaches(&self, write_place: usize, delay: f64) -> bool {
        delay <= 0.0 || write_place - self.history_start.max(self.dumped_at).min(write_place) >= delay.ceil() as usize + 2
    }

    /// Moves tap `tap` on by one sample toward a changed TIME: a crossfade from the delay now to the new one, once the
    /// ring reaches it.
    fn glide(&mut self, tap: usize, write_place: usize, target: f64) {
        let fade_length = self.samples_in(SPLICE_FADE_SECONDS);
        let reachable = self.reaches(write_place, target);
        let state = &mut self.taps[tap];
        state.fade_left = state.fade_left.saturating_sub(1);
        if state.fade_left == 0 && state.now != target && reachable {
            state.previous = state.now;
            state.now = target;
            state.fade_left = fade_length;
        }
    }

    /// Gives `seconds` as whole samples at the rate now.
    fn samples_in(&self, seconds: f64) -> usize {
        (seconds * self.rate as f64).round() as usize
    }

    /// Gives the sample of `channel` written `age` samples before `write_place`; silence for one from before the last
    /// DUMP. Why: what was held back is never aired, by any tap.
    fn sample(&self, channel: usize, write_place: usize, age: usize) -> f64 {
        if age > write_place - self.dumped_at.min(write_place) {
            return 0.0;
        }
        self.rings[channel][write_place.wrapping_sub(age) & self.mask] as f64
    }

    /// Reads `channel` `delay` samples behind `write_place`, between the samples.
    fn read(&self, channel: usize, write_place: usize, (base, weights): (usize, [f64; 4])) -> f64 {
        (0..4).map(|point| weights[point] * self.sample(channel, write_place, base + point)).sum()
    }

    /// Gives how many samples further back the next splice goes: the lag from `shortest` to `longest` at which the sound
    /// before `delay` correlates best (all channels summed); `longest` in silence.
    ///
    /// Why: a splice of a whole number of pitch periods keeps the waveform continuous, so the pitch is kept.
    fn splice_lag(&self, write_place: usize, delay: usize, shortest: usize, longest: usize) -> usize {
        let window = self.samples_in(SPLICE_FADE_SECONDS);
        let history: Vec<f64> = (0..window + longest)
            .map(|back| (0..self.rings.len()).map(|channel| self.sample(channel, write_place, delay + back)).sum())
            .collect();
        let mut best = (longest, 0.0);
        for lag in shortest..=longest {
            let (mut product, mut energy) = (0.0, 0.0);
            for (playing, earlier) in history[..window].iter().zip(&history[lag..lag + window]) {
                product += playing * earlier;
                energy += earlier * earlier;
            }
            let score = if energy > 0.0 { product / energy.sqrt() } else { 0.0 };
            if score > best.1 { best = (lag, score); }
        }
        best.0
    }

    /// Moves tap `tap` on by one sample of a rebuild: earns `DUMP_SPEED` of delay, and splices it in when there is enough.
    fn rebuild(&mut self, tap: usize, write_place: usize, target: f64) {
        let mut state = self.taps[tap];
        state.fade_left = state.fade_left.saturating_sub(1);
        let remaining = target - state.now;
        if remaining > 1e-9 {
            state.owed += DUMP_SPEED;
            let shortest = self.samples_in(SHORTEST_SPLICE_SECONDS);
            let longest = self.samples_in(LONGEST_SPLICE_SECONDS);
            // The last splice goes exactly to the time; the others leave at least a shortest splice for it.
            let last = remaining <= longest as f64;
            let needed = if last { remaining } else { longest as f64 };
            if state.fade_left == 0 && state.owed >= needed - 1e-6 {
                let step = if last {
                    remaining
                } else {
                    let reach = longest.min((remaining - shortest as f64) as usize).max(shortest);
                    self.splice_lag(write_place, state.now as usize, shortest, reach) as f64
                };
                state.previous = state.now;
                state.now = if last { target } else { state.now + step };
                state.owed -= step;
                state.fade_left = self.samples_in(SPLICE_FADE_SECONDS);
            }
        } else {
            state.refilling = false;
        }
        self.taps[tap] = state;
    }

    /// Runs one block: each channel written into its ring, then the taps read back between the samples and summed.
    ///
    /// Why: the Tap's rack worker and the browser's WebAssembly call it for each block.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        self.blocks += 1;
        if sample_rate != self.rate {
            self.rate = sample_rate;
            self.rings.clear();
            for tap in 0..TAPS {
                let target = self.target(tap);
                self.taps[tap].jump(target);
            }
        }
        // A tap with no delay yet (new) or one that is off goes to its TIME at once; a changed TIME is followed sample
        // by sample below. A longer TIME during a rebuild is part of that rebuild.
        for tap in 0..TAPS {
            let target = self.target(tap);
            if self.taps[tap].now < 0.0 || !(tap == 0 || self.on(tap)) { self.taps[tap].jump(target); }
            if self.taps[tap].now >= target { self.taps[tap].refilling = false; }
        }
        if self.dump {
            self.dump = false;
            let shortest = (0..TAPS).filter(|&tap| self.on(tap)).map(|tap| self.taps[tap].now).fold(f64::INFINITY, f64::min);
            if shortest.is_finite() {
                for tap in 0..TAPS {
                    let delay = (self.taps[tap].now - shortest).max(0.0);
                    self.taps[tap].jump(delay);
                    self.taps[tap].refilling = delay < self.target(tap);
                }
                self.dumped_at = self.written;
            }
        }
        if !self.size(channels.len()) {
            // No memory for the delay (the source got more channels or a higher rate). Silence, because sound that nobody
            // held back must not go out; OUT passes it as always.
            if self.insert {
                channels.iter_mut().for_each(|channel| channel.fill(0.0));
            }
            return;
        }
        if !self.insert {
            // OUT: straight through, the ring still filled so IN comes back with its delay.
            for (channel_index, channel) in channels.iter().enumerate() {
                for (frame, &sample) in channel.iter().enumerate() { self.rings[channel_index][(self.written + frame) & self.mask] = sample; }
            }
            self.written += channels[0].len();
            return;
        }
        let gains: Vec<(usize, f64)> = (0..TAPS).filter(|&tap| self.on(tap) || tap == 0).map(|tap| (tap, if self.on(tap) { 10f64.powf(self.taps[tap].level_decibels / 20.0) } else { 0.0 })).collect();
        let frames = channels[0].len();
        let targets: Vec<f64> = (0..TAPS).map(|tap| self.target(tap)).collect();
        let mask = self.mask;
        let fade_length = self.samples_in(SPLICE_FADE_SECONDS);
        // Reads between the samples: the first of the four samples and their weights.
        let place = |delay: f64| {
            let base = if delay >= 1.0 { delay.floor() as usize - 1 } else { 0 };
            (base, lagrange(delay - base as f64))
        };
        for frame in 0..frames {
            let write_place = self.written + frame;
            for (channel_index, channel) in channels.iter().enumerate() {
                self.rings[channel_index][write_place & mask] = channel[frame];
            }
            // the reads of this sample: during a splice, the one it comes from and the one it goes to
            let mut reads = [(place(0.0), None, 0.0f64); TAPS];
            for (read_index, &(tap, gain)) in gains.iter().enumerate() {
                if self.taps[tap].refilling {
                    self.rebuild(tap, write_place, targets[tap]);
                } else {
                    self.glide(tap, write_place, targets[tap]);
                }
                let state = self.taps[tap];
                let splice = (state.fade_left > 0).then(|| {
                    // raised cosine from the old read (share 0) to the new one (share 1); the two gains add to 1
                    let share = 0.5 - 0.5 * (std::f64::consts::PI * (1.0 - state.fade_left as f64 / fade_length as f64)).cos();
                    (place(state.previous), share)
                });
                reads[read_index] = (place(state.now), splice, gain);
            }
            for (channel_index, channel) in channels.iter_mut().enumerate() {
                let mut output = 0.0f64;
                for &(now, splice, gain) in reads.iter().take(gains.len()) {
                    if gain == 0.0 { continue; }
                    let mut read = self.read(channel_index, write_place, now);
                    if let Some((previous, share)) = splice {
                        read = share * read + (1.0 - share) * self.read(channel_index, write_place, previous);
                    }
                    output += gain * read;
                }
                channel[frame] = output as f32;
            }
        }
        self.written += frames;
    }

    /// Runs one block with the KEY input beside it: as `process`, and with COVER the KEY goes out while a DUMP rebuilds.
    pub fn process_keyed(&mut self, sample_rate: u32, channels: &mut [&mut [f32]], key: &[&[f32]]) {
        let was_covering = self.covering();
        self.process(sample_rate, channels);
        let covered = self.cover && self.insert && (was_covering || self.covering());
        if !covered && self.cover_share == 0.0 {
            return;
        }
        // in at once (what is said now must not be heard), out over one fade (no click)
        let step = 1.0 / self.samples_in(SPLICE_FADE_SECONDS).max(1) as f64;
        let start = if covered { 1.0 } else { self.cover_share };
        let share_at = |frame: usize| if covered { 1.0 } else { (start - step * (frame + 1) as f64).max(0.0) };
        for (channel_index, channel) in channels.iter_mut().enumerate() {
            let cover = if key.is_empty() { None } else { Some(key[channel_index % key.len()]) };
            for (frame, sample) in channel.iter_mut().enumerate() {
                let share = share_at(frame);
                let covering_sample = cover.and_then(|cover| cover.get(frame)).copied().unwrap_or(0.0) as f64;
                *sample = (share * covering_sample + (1.0 - share) * *sample as f64) as f32;
            }
        }
        let frames = channels.first().map_or(0, |channel| channel.len());
        self.cover_share = if frames == 0 { start } else { share_at(frames - 1) };
    }

    /// Gives whether the KEY input is used. Why: the Tap offers the KEY picker only then.
    pub fn keyed(&self) -> bool {
        self.cover
    }

    /// Gives the settings. Why: the Tap's API (Application Programming Interface), racks.json and the face.
    pub fn settings(&self) -> Value {
        let tap = self.taps[self.selected - 1];
        let metres = tap.milliseconds / 1000.0 * sound_speed(self.temperature_celsius);
        let mut settings = json!({
            "insert": self.insert, "cover": self.cover, "sel": self.selected, "ms": tap.milliseconds, "level_db": tap.level_decibels, "temp_c": self.temperature_celsius, "dump": false,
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
        let mut cover = self.cover;
        if let Some(value) = changes.get("sel") { selected = number("sel", value, 1.0, TAPS as f64)?.round() as usize; }
        for tap in 0..TAPS {
            if let Some(value) = changes.get(&format!("ms{}", tap + 1)) { taps[tap].milliseconds = number("ms", value, 0.0, LONGEST_MILLISECONDS)?; }
            if let Some(value) = changes.get(&format!("level{}_db", tap + 1)) { taps[tap].level_decibels = number("level_db", value, OFF_DECIBELS, HIGHEST_DECIBELS)?; }
        }
        for (name, value) in changes {
            match name.as_str() {
                "insert" => insert = flag(name, value)?,
                "cover" => cover = flag(name, value)?,
                "ms" => taps[selected - 1].milliseconds = number(name, value, 0.0, LONGEST_MILLISECONDS)?,
                "level_db" => taps[selected - 1].level_decibels = number(name, value, OFF_DECIBELS, HIGHEST_DECIBELS)?,
                "temp_c" => temperature = number(name, value, -20.0, 50.0)?,
                "dump" => dump = flag(name, value)?,
                "sel" | "samples" | "metres" | "feet" | "rebuild" => {}
                _ if name.starts_with("ms") || name.starts_with("level") => {}
                _ => return Err(format!("M423 has no control '{name}'")),
            }
        }
        let old_length = self.needed_length();
        let old_taps = std::mem::replace(&mut self.taps, taps);
        // Only a longer TIME is refused, so that a shorter one always helps.
        if self.rate > 0 && self.needed_length() > old_length {
            if let Some(problem) = refusal(self.needed_length(), self.channel_count) {
                self.taps = old_taps;
                return Err(problem);
            }
        }
        self.insert = insert;
        self.cover = cover;
        self.selected = selected;
        self.temperature_celsius = temperature;
        if dump {
            self.dump = true;
            self.dumps += 1;
        }
        Ok(())
    }

    /// Gives the meters. Why: IN and REBUILD lamps, each tap's delay now in samples.
    pub fn meters(&self) -> Value {
        let held = if self.rate > 0 && !self.rings.is_empty() { Some((self.mask + 1) as f64 / self.rate as f64) } else { None };
        json!({"lamp": self.insert, "rebuild": self.rebuilding() || self.dump,
               "programme_seconds": self.programme_seconds(), "held_seconds": held, "dumps": self.dumps,
               "covering": self.covering(), "blocks": self.blocks, "error": self.problem,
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
        // the delay grows in splices of at most 20 milliseconds, so it is never more than one splice behind
        let now = delay.meters()["now"][0].as_f64().unwrap();
        assert!(now <= 0.02 * RATE as f64 + 1.0, "after 1 s: {now} samples");
        run(&mut delay, &vec![0.0; 9 * RATE as usize], 4096);
        let now = delay.meters()["now"][0].as_f64().unwrap();
        assert!((now - 0.2 * RATE as f64).abs() <= 0.02 * RATE as f64 + 1.0, "after 10 s: {now} samples");
        run(&mut delay, &vec![0.0; 100 * RATE as usize], 4096);
        assert!(!delay.rebuilding());
        assert_eq!(delay.meters()["now"][0], json!(2.0 * RATE as f64));
    }

    /// Gives `length` samples of a voice-like tone: `fundamental` hertz and its second and third harmonics.
    fn tone(fundamental: f64, start: usize, length: usize) -> Vec<f32> {
        (start..start + length)
            .map(|index| {
                let angle = 2.0 * std::f64::consts::PI * fundamental * index as f64 / RATE as f64;
                (0.5 * angle.sin() + 0.25 * (2.0 * angle).sin() + 0.1 * (3.0 * angle).sin()) as f32
            })
            .collect()
    }
    /// Gives the frequency of the rising zero crossings of `sound`, hertz.
    fn frequency(sound: &[f32]) -> f64 {
        let crossings: Vec<f64> = sound.windows(2).enumerate().filter(|(_, pair)| pair[0] < 0.0 && pair[1] >= 0.0)
            .map(|(index, pair)| index as f64 + (-pair[0] / (pair[1] - pair[0])) as f64)
            .collect();
        (crossings.len() - 1) as f64 / (crossings[crossings.len() - 1] - crossings[0]) * RATE as f64
    }
    /// Gives the largest step from one sample to the next.
    fn largest_step(sound: &[f32]) -> f32 {
        sound.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max)
    }

    #[test]
    fn the_rebuild_keeps_the_pitch() {
        // The stated limit: during a rebuild the pitch stays within 0.1 percent (under 2 cents) and no sample step is
        // more than 10 percent above the largest of the source (no click). A 2 percent slow read would be 34 cents flat.
        for fundamental in [97.3, 131.0, 219.7, 997.0] {
            let mut delay = LongDelay::new();
            set(&mut delay, json!({"ms": 1000.0}));
            run(&mut delay, &tone(fundamental, 0, 2 * RATE as usize), 256);
            set(&mut delay, json!({"dump": true}));
            let input = tone(fundamental, 2 * RATE as usize, 40 * RATE as usize);
            let output = run(&mut delay, &input, 256);
            let rebuilt = &output[RATE as usize..];
            let measured = frequency(rebuilt);
            assert!((measured / fundamental - 1.0).abs() < 0.001, "{fundamental} hertz came out at {measured}");
            assert!(largest_step(rebuilt) <= 1.1 * largest_step(&input), "click at {fundamental} hertz: {}", largest_step(rebuilt));
        }
    }

    #[test]
    fn no_tap_airs_what_was_held_back_and_channels_stay_together() {
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms1": 500.0, "level1_db": 0.0, "ms2": 900.0, "level2_db": 0.0}));
        let mut left = vec![0.5f32; RATE as usize];
        let mut right = left.clone();
        delay.process(RATE, &mut [&mut left, &mut right]);
        set(&mut delay, json!({"dump": true}));
        // silence after the DUMP: tap 2, 400 milliseconds behind tap 1, must not play the loud second held before it
        let mut left = vec![0.0f32; 30 * RATE as usize];
        let mut right = left.clone();
        delay.process(RATE, &mut [&mut left, &mut right]);
        assert!(left.iter().chain(&right).all(|&sample| sample == 0.0));
        assert!(!delay.rebuilding());
        // the same click on both channels comes out on both at the same samples, during a rebuild too
        set(&mut delay, json!({"dump": true}));
        let mut left = tone(131.0, 0, 3 * RATE as usize);
        let mut right = left.clone();
        delay.process(RATE, &mut [&mut left, &mut right]);
        assert_eq!(left, right);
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
    #[test]
    fn a_change_of_time_has_no_click_and_no_gap() {
        // a 997 hertz tone: its own largest step is 2 π 997 / 48000 = 0.13; a jump of the read place would step up to 2
        let tone: Vec<f32> = (0..RATE as usize * 3).map(|sample| (std::f64::consts::TAU * 997.0 * sample as f64 / RATE as f64).sin() as f32).collect();
        for (before, after) in [(100.0, 37.3), (100.0, 612.4)] {
            let mut delay = LongDelay::new();
            set(&mut delay, json!({"ms": before}));
            let mut output = run(&mut delay, &tone[..RATE as usize], 480);
            set(&mut delay, json!({"ms": after}));
            output.extend(run(&mut delay, &tone[RATE as usize..], 480));
            let playing = &output[RATE as usize / 2..];
            assert!(largest_step(playing) < 0.27, "{before} to {after}: a step of {}", largest_step(playing));
            // no silence: every 2 milliseconds holds the tone
            assert!(playing.chunks_exact(96).all(|piece| piece.iter().any(|sample| sample.abs() > 0.05)), "{before} to {after}: a gap");
            assert!(!delay.rebuilding(), "{before} to {after}");
            // and it is at the new delay at the end
            let last = output.len() - 1;
            let wanted = (std::f64::consts::TAU * 997.0 * (last as f64 - after * RATE as f64 / 1000.0) / RATE as f64).sin();
            assert!((output[last] as f64 - wanted).abs() < 0.01, "{before} to {after}: {} for {wanted}", output[last]);
        }
    }

    #[test]
    fn a_longer_time_outside_a_rebuild_jumps() {
        // 2 seconds, then 4: as soon as the sound is there the delay is 4 seconds, not 2 percent a second longer
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 2000.0}));
        run(&mut delay, &vec![0.0; 6 * RATE as usize], 4096);
        set(&mut delay, json!({"ms": 4000.0}));
        run(&mut delay, &vec![0.0; 4 * RATE as usize], 4096);
        assert_eq!(delay.meters()["now"][0], json!(4.0 * RATE as f64));
        assert!(!delay.rebuilding() && !delay.covering());
    }

    #[test]
    fn the_programme_delay_dumps_at_once_and_grows_back() {
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 2000.0}));
        assert_eq!(delay.meters()["programme_seconds"], Value::Null);
        run(&mut delay, &vec![0.0; 3 * RATE as usize], 4096);
        assert_eq!(delay.meters()["programme_seconds"], json!(2.0));
        set(&mut delay, json!({"dump": true}));
        // before the next block: the press is already told
        assert_eq!((delay.meters()["programme_seconds"].clone(), delay.meters()["dumps"].clone(), delay.meters()["covering"].clone()), (json!(0.0), json!(1), json!(true)));
        run(&mut delay, &vec![0.0; 25 * RATE as usize], 4096);
        let seconds = delay.meters()["programme_seconds"].as_f64().unwrap();
        assert!((seconds - 0.5).abs() < 0.025, "after 25 s: {seconds}");
        assert_eq!(delay.meters()["covering"], json!(true));
        set(&mut delay, json!({"insert": false}));
        assert_eq!(delay.meters()["programme_seconds"], json!(0.0));
    }

    #[test]
    fn cover_sends_the_key_only_while_a_dump_rebuilds() {
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 100.0, "cover": true}));
        assert!(delay.keyed());
        let block = |delay: &mut LongDelay, frames: usize, key: bool| {
            let mut programme = vec![0.25f32; frames];
            let cover = vec![-0.5f32; frames];
            let keys: Vec<&[f32]> = if key { vec![&cover] } else { Vec::new() };
            delay.process_keyed(RATE, &mut [&mut programme], &keys);
            programme
        };
        assert_eq!(block(&mut delay, 9600, true)[9599], 0.25);
        set(&mut delay, json!({"dump": true}));
        assert!(block(&mut delay, 4800, true).iter().all(|&sample| sample == -0.5), "the cover from the first sample");
        assert!(block(&mut delay, 4800, false).iter().all(|&sample| sample == 0.0), "no KEY: silence");
        // 100 milliseconds at 2 percent: back after 5 seconds
        block(&mut delay, 6 * RATE as usize, true);
        let back = block(&mut delay, 4800, true);
        assert!(!delay.covering() && back[4799] == 0.25, "{}", back[4799]);
        assert!(largest_step(&back) < 0.01);
        set(&mut delay, json!({"cover": false, "dump": true}));
        assert!(!delay.keyed());
        assert_eq!(block(&mut delay, 4800, true)[4799], 0.25);
    }

    #[test]
    fn a_knob_that_turns_is_followed_without_clicks() {
        let tone: Vec<f32> = (0..RATE as usize * 2).map(|sample| (std::f64::consts::TAU * 997.0 * sample as f64 / RATE as f64).sin() as f32).collect();
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 200.0}));
        let mut output = Vec::new();
        for (block, piece) in tone.chunks(256).enumerate() {
            if block > 100 { set(&mut delay, json!({"ms": 200.0 - (block.min(300) - 100) as f64 * 0.7})); }
            output.extend(run(&mut delay, piece, 256));
        }
        assert!(largest_step(&output[RATE as usize / 2..]) < 0.27);
    }


    /// A TIME with no memory for it is refused and nothing changes. When the source changes so that there is no memory, the
    /// module gives silence and says why, and a shorter TIME brings the sound back.
    #[test]
    fn a_time_with_no_memory_is_refused_and_does_not_end_the_program() {
        const FAST: u32 = 768_000;
        let play = |delay: &mut LongDelay, rate: u32, channel_count: usize| {
            let mut channels = vec![vec![0.5f32; 16]; channel_count];
            let mut slices: Vec<&mut [f32]> = channels.iter_mut().map(Vec::as_mut_slice).collect();
            delay.process(rate, &mut slices);
            channels
        };
        let mut delay = LongDelay::new();
        play(&mut delay, FAST, 64);
        let before = delay.settings();
        let refused = delay.set(json!({"ms": 60_000.0, "temp_c": 5.0}).as_object().unwrap());
        assert!(refused.unwrap_err().contains("64 channels"));
        assert_eq!(delay.settings(), before);

        // a minute is set while the source is small, or before there is one; then the source grows
        let mut delay = LongDelay::new();
        set(&mut delay, json!({"ms": 60_000.0}));
        assert_eq!(play(&mut delay, FAST, 64), vec![vec![0.0f32; 16]; 64]);
        assert!(delay.meters()["error"].as_str().unwrap().contains("64 channels"));
        delay.problem = "the first text".into();
        play(&mut delay, FAST, 64);
        assert_eq!(delay.problem, "the first text", "the next block asks for no memory and makes no text");
        set(&mut delay, json!({"insert": false}));
        assert_eq!(play(&mut delay, FAST, 64)[63], vec![0.5; 16], "OUT passes the sound");
        set(&mut delay, json!({"insert": true, "ms": 0.0}));
        // past the crossfade of 10 milliseconds
        let last = (0..500).map(|_block| play(&mut delay, FAST, 64)).last().unwrap();
        assert!(last[63].iter().all(|sample| (sample - 0.5).abs() < 1e-6));
        assert_eq!(delay.meters()["error"], "");
    }
}
