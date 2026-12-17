// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Cuts the lows below 1 kHz with a linear-phase high pass of the M404F FIR Filter, and reads the delay it adds.

use serde_json::json;
use wbs_fir_filter::{BLOCK, M404F};

fn main() {
    let mut fir = M404F::new();
    // type: "lp" or "hp"; your own coefficients: {"coefs": "0.25 0.5 0.25"} or {"wav": "<a WAV file in base64>"}
    fir.set(json!({"type": "hp", "hz": 1000.0, "taps": 1023, "beta": 8.0}).as_object().unwrap()).unwrap();
    let (mut left, mut right) = (vec![0.5_f32; 48_000], vec![0.5_f32; 48_000]);
    fir.process(48_000, &mut [&mut left, &mut right]);
    println!("latency {} samples, the filter's own delay {} samples", fir.latency(), fir.group_delay());
    assert_eq!(fir.latency(), BLOCK);
    assert!(left[47_999].abs() < 0.001, "the steady level is gone");
}
