// SPDX-License-Identifier: MIT OR Apache-2.0
//! What it costs to hand over a 4K picture and a piece of sound.

#![deny(unsafe_code)]
#![warn(missing_docs)]

#[cfg(target_os = "linux")]
#[path = "../tests/support/buffer.rs"]
mod buffer;

fn main() {
    #[cfg(target_os = "linux")]
    linux::all();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::hint::black_box;
    use std::os::fd::AsFd;
    use std::time::{Duration, Instant};

    use beonux_common::handover::desk::Desk;
    use beonux_common::handover::words::{Picture, Piece, Points, Samples, Sound, Word};
    use beonux_common::handover::{Event, Handover, Reader};

    use super::buffer::{self, Made};

    const PICTURE: Piece = Piece::Picture(Picture {
        points: Points::Nv12,
        width: 3840,
        height: 2160,
        row: 3840,
        colours: [1, 1, 1, 0],
    });
    const SOUND: Piece = Piece::Sound(Sound {
        samples: Samples::F32,
        channels: 2,
        rate: 48_000,
        frames: 1024,
    });

    pub fn all() {
        hand_over("hand over a 4K picture, one copy on each side", PICTURE, 40);
        hand_over("hand over 1024 frames of sound", SOUND, 2);
        // Needs /dev/udmabuf. The size does not matter: only a number goes to the window.
        match buffer::make(4096) {
            Ok(made) => show_on_the_card(&made),
            Err(_) => println!("not measured: /dev/udmabuf cannot be used"),
        }
        check_records();
    }

    /// The limits leave room for the slow and shared computers of the CI.
    fn tell(name: &str, mut times: Vec<Duration>, limit: u64) {
        let limit = Duration::from_millis(limit);
        times.sort();
        let middle = times[times.len() / 2];
        println!("{name:<44} {middle:>10.1?}   limit {limit:?}");
        assert!(middle < limit, "{name} is too slow");
    }

    fn hand_over(name: &str, piece: Piece, limit: u64) {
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
        tell(name, (0..200).map(step).skip(20).collect(), limit);
    }

    fn show_on_the_card(made: &Made) {
        let mut both = Handover::new(1, 64).unwrap();
        let theirs = both.window.open_cards().unwrap();
        let (reader, mut orders) = Reader::new(both.files, 1, 64).unwrap();
        let mut cards = reader.cards(theirs, 1).unwrap();
        let card = buffer::picture(64, 16).0;
        made.fill(7);
        assert_eq!(buffer::ends(made.buffer.as_fd(), 4096), [7; 2]);
        let step = |time| {
            let start = Instant::now();
            cards.show(0, &card, made.buffer.as_fd(), (), time).unwrap();
            let Event::Card(held, _) = both.window.hear().unwrap() else {
                panic!("not a picture on the card")
            };
            assert!(held.is_ready(Duration::ZERO));
            drop(held);
            let taken = start.elapsed();
            both.window.remote().note(0, 0).unwrap();
            orders.hear().unwrap();
            taken
        };
        let times = (0..2000).map(step).skip(20).collect();
        tell("show a picture on the graphics card", times, 1);
    }

    fn check_records() {
        let (place, time, piece) = (0, 0, PICTURE);
        let word = Word::Piece { place, time, piece }.write(0);
        let thousand = |_| {
            let mut desk = Desk::new(1, 20_000_000);
            let start = Instant::now();
            for _ in 0..1000 {
                black_box(desk.hear(black_box(&word))).unwrap();
                desk.give_back(0);
            }
            start.elapsed()
        };
        tell("check 1000 records", (0..100).map(thousand).collect(), 1);
    }
}
