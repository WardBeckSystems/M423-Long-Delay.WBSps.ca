// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Delays one click by 500.01 milliseconds (a place between two samples), on one channel, with no Tap.
use serde_json::json;
use wbs_m423::LongDelay;

fn main() {
    let mut delay = LongDelay::new();
    delay.set(json!({"ms": 500.01}).as_object().unwrap()).expect("good settings");
    let mut sound = vec![0.0f32; 48_000];
    sound[0] = 1.0; // the click
    delay.process(48_000, &mut [&mut sound]);
    let at = (0..sound.len()).max_by(|first, second| sound[*first].abs().total_cmp(&sound[*second].abs())).unwrap();
    assert_eq!(at, 24_000);
    println!("the click comes out at sample {at}: {} m away", delay.settings()["metres"]);
}
