// SPDX-License-Identifier: MIT OR Apache-2.0
//! What it costs to write and to read the list of a film with 64 sounds.

#![deny(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use beonux_common::fields::{Reader, Writer};

const SOUNDS: u64 = 64;

fn written() -> Vec<u8> {
    let mut writer = Writer::default();
    for number in 0..SOUNDS {
        writer.add_number(number);
        writer.add_text("fr", 35);
        writer.add_text("Commentaire du réalisateur", 200);
    }
    writer.bytes()
}

fn read(bytes: &[u8]) -> u64 {
    let mut reader = Reader::new(bytes);
    let mut sounds = 0;
    while !reader.is_over() {
        assert_eq!(reader.number(), Some(sounds));
        assert!(reader.text(35).is_some() && reader.text(200).is_some());
        sounds += 1;
    }
    sounds
}

/// The middle of a thousand times. The limit leaves room for the slow computers of the CI.
fn tell(name: &str, step: &dyn Fn()) {
    let limit = Duration::from_micros(100);
    let mut times: Vec<_> = (0..1000)
        .map(|_| {
            let start = Instant::now();
            step();
            start.elapsed()
        })
        .collect();
    times.sort();
    println!("{name:<44} {:>10.1?}   limit {limit:?}", times[500]);
    assert!(times[500] < limit, "{name} is too slow");
}

fn main() {
    let bytes = written();
    assert_eq!(read(&bytes), SOUNDS);
    tell("write a list of 64 sounds", &|| {
        black_box(written());
    });
    tell("read a list of 64 sounds", &|| {
        black_box(read(black_box(&bytes)));
    });
}
