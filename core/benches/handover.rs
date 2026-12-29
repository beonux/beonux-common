// SPDX-License-Identifier: MIT OR Apache-2.0
//! What it costs to hand over a 4K picture and a piece of sound.
#![allow(missing_docs)]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    use std::hint::black_box;
    use std::time::{Duration, Instant};

    use beonux_common::handover::desk::Desk;
    use beonux_common::handover::words::{Picture, Piece, Points, Samples, Sound, Word};
    use beonux_common::handover::{Event, Handover, Reader};

    let picture = Piece::Picture(Picture {
        points: Points::Nv12,
        width: 3840,
        height: 2160,
        row: 3840,
        colours: [1, 1, 1, 0],
    });
    let sound = Piece::Sound(Sound {
        samples: Samples::F32,
        channels: 2,
        rate: 48_000,
        frames: 1024,
    });
    // The limits leave room for the slow and shared computers of the CI.
    let tell = |name: &str, mut times: Vec<Duration>, limit: Duration| {
        times.sort();
        let middle = times[times.len() / 2];
        println!("{name:<44} {middle:>10.1?}   limit {limit:?}");
        assert!(middle < limit, "{name} is too slow");
    };

    for (name, piece, limit) in [
        ("hand over a 4K picture, one copy on each side", picture, 40),
        ("hand over 1024 frames of sound", sound, 2),
    ] {
        let size = piece.bytes().unwrap();
        let both = Handover::new(4, size).unwrap();
        let (reader, mut orders) = Reader::new(both.files, 4, size).unwrap();
        std::thread::spawn(move || while orders.hear().is_ok() {});
        let (mut window, from, mut into) = (both.window, vec![7; size], vec![0; size]);
        let step = |time| {
            let start = Instant::now();
            let mut room = reader.room(0, 0).unwrap().unwrap();
            room.write(0, &from).unwrap();
            room.send(piece, time).unwrap();
            let Event::Piece(held, _) = window.hear().unwrap() else {
                panic!("not a piece")
            };
            held.copy(&mut into);
            start.elapsed()
        };
        tell(
            name,
            (0..200).map(step).skip(20).collect(),
            Duration::from_millis(limit),
        );
    }

    let word = Word::Piece {
        place: 0,
        time: 0,
        piece: picture,
    }
    .write(0);
    let thousand = |_| {
        let mut desk = Desk::new(1, 20_000_000);
        let start = Instant::now();
        for _ in 0..1000 {
            black_box(desk.hear(black_box(&word))).unwrap();
            desk.give_back(0);
        }
        start.elapsed()
    };
    tell(
        "check 1000 records",
        (0..100).map(thousand).collect(),
        Duration::from_millis(1),
    );
}
