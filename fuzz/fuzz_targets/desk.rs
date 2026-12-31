// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever records come, and whatever the window does between them, no place is with both
//! sides, no piece is larger than its place, time never goes back, and a refusal stays.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_common::handover::desk::{Desk, MOST, News};
use beonux_common::handover::words::{Buffer, Bytes, Piece, Samples, Sound, WORD, Word};
use libfuzzer_sys::fuzz_target;

const COUNT: u8 = 5;
/// Some right pieces are larger than this.
const SIZE: usize = 400;

/// What the window should believe, written down a second time and more simply.
struct Window {
    desk: Desk,
    held: Vec<u8>,
    /// Buffers of the graphics card that it has, and those that ever came.
    cards: Vec<u8>,
    known: Vec<u8>,
    last: [u64; 3],
    turn: u32,
}

fn kind(piece: &Piece) -> usize {
    match piece {
        Piece::Picture(_) => 0,
        Piece::Sound(_) => 1,
        Piece::Bytes(_) => 2,
    }
}

impl Window {
    /// Take in a record. False when the film ends.
    fn hear(&mut self, record: &[u8; WORD]) -> bool {
        match self.desk.hear(record) {
            Ok(News::Piece { place, time, piece }) => {
                let last = &mut self.last[kind(&piece)];
                assert!(time >= *last && piece.bytes().is_some_and(|bytes| bytes <= SIZE));
                *last = time;
                self.hold(place);
            }
            Ok(News::Old(place)) => {
                assert!(self.turn > 0, "nothing is old in the first turn");
                self.hold(place);
            }
            Ok(News::Card { place, time, buffer }) => {
                assert!(time >= self.last[0]);
                self.last[0] = time;
                self.hold_card(place, buffer);
            }
            Ok(News::OldCard(place, buffer)) => {
                assert!(self.turn > 0, "nothing is old in the first turn");
                self.hold_card(place, buffer);
            }
            Ok(_) => {}
            Err(wrong) => {
                assert_eq!(self.desk.hear(&Word::End.write(self.turn)), Err(wrong));
                return false;
            }
        }
        true
    }

    fn hold(&mut self, place: u8) {
        assert!(place < COUNT && !self.held.contains(&place));
        self.held.push(place);
    }

    fn hold_card(&mut self, place: u8, buffer: Buffer) {
        assert!(place < MOST && !self.cards.contains(&place));
        match buffer {
            Buffer::Known => assert!(self.known.contains(&place)),
            Buffer::New => self.known.push(place),
            Buffer::First => self.known = vec![place],
        }
        self.cards.push(place);
    }

    /// Give places back, also one that the window may not have, or begin a new turn.
    fn act(&mut self, what: u8) {
        if what & 1 != 0 && !self.held.is_empty() {
            let place = self.held.swap_remove(usize::from(what >> 4) % self.held.len());
            assert!(self.desk.give_back(place));
        }
        if what & 2 != 0 {
            let was_given = self.desk.give_back(what >> 4);
            assert_eq!(was_given, take(&mut self.held, what >> 4));
        }
        if what & 8 != 0 {
            let was_given = self.desk.give_back_card(what >> 4);
            assert_eq!(was_given, take(&mut self.cards, what >> 4));
        }
        if what & 4 != 0 {
            self.turn = self.desk.new_turn();
            self.last = [0; 3];
        }
    }
}

/// Take this place out, and say whether it was there.
fn take(places: &mut Vec<u8>, place: u8) -> bool {
    let count = places.len();
    places.retain(|other| *other != place);
    places.len() < count
}

/// A right piece of sound, so that a film goes on for a while.
fn right(bytes: &[u8; WORD], turn: u32) -> [u8; WORD] {
    let sound = Sound {
        samples: Samples::S16,
        channels: 1,
        rate: 48_000,
        frames: 1 + u32::from(bytes[0]),
    };
    let turn = turn.saturating_sub(u32::from(bytes[3] & 1));
    if bytes[4] & 2 != 0 {
        let word = Word::Card {
            place: bytes[1] % 16,
            time: u64::from(bytes[2]),
            buffer: [Buffer::Known, Buffer::New, Buffer::First][usize::from(bytes[5]) % 3],
        };
        return word.write(turn);
    }
    let word = Word::Piece {
        place: bytes[1] % COUNT,
        time: u64::from(bytes[2]),
        piece: if bytes[4] & 1 == 0 {
            Piece::Sound(sound)
        } else {
            Piece::Bytes(Bytes {
                about: bytes[5],
                length: sound.frames,
            })
        },
    };
    word.write(turn)
}

fuzz_target!(|bytes: &[u8]| {
    let mut desk = Desk::new(COUNT, SIZE);
    desk.open_cards();
    let mut window = Window {
        desk,
        held: Vec::new(),
        cards: Vec::new(),
        known: Vec::new(),
        last: [0; 3],
        turn: 0,
    };
    for step in bytes.chunks_exact(WORD + 1) {
        let mut record: [u8; WORD] = step[1..].try_into().expect("a step has this length");
        if step[0] & 8 != 0 {
            record = right(&record, window.turn);
        }
        if !window.hear(&record) {
            return;
        }
        window.act(step[0]);
    }
});
