// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of lib.rs.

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
