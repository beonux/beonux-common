// SPDX-License-Identifier: MIT OR Apache-2.0
//! Who has which place, and what the window believes.
//!
//! Like the words, this is pure: it holds numbers and touches nothing.

use super::taken::taken;
use super::words::{Piece, WORD, Word, Wrong};

/// The most places a memory can have.
pub const MOST: u8 = 32;
/// Records that may follow each other without a piece of the current turn.
const PATIENCE: u32 = 256;

/// The places that one side has, each as one bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Places(u32);

impl Places {
    /// The first `count` places.
    #[must_use]
    pub fn first(count: u8) -> Self {
        Self(u32::MAX.checked_shr(u32::from(MOST.saturating_sub(count))).unwrap_or(0))
    }

    /// Whether this place is among them.
    #[must_use]
    pub fn has(self, place: u8) -> bool {
        place < MOST && self.0 & (1 << place) != 0
    }

    /// How many there are.
    #[must_use]
    pub fn count(self) -> u8 {
        self.0.count_ones() as u8
    }

    /// Put a place in. False when it was already there or does not exist.
    pub fn put(&mut self, place: u8) -> bool {
        let new = place < MOST && !self.has(place);
        if new {
            self.0 |= 1 << place;
        }
        new
    }

    /// Take a place out. False when it was not there.
    pub fn take(&mut self, place: u8) -> bool {
        let there = self.has(place);
        if there {
            self.0 &= !(1 << place);
        }
        there
    }

    /// Take the lowest place out.
    pub fn take_any(&mut self) -> Option<u8> {
        let place = self.0.trailing_zeros() as u8;
        self.take(place).then_some(place)
    }
}

/// What a record means for the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// A piece to show or to play. The window has its place now.
    Piece {
        /// The place in the memory.
        place: u8,
        /// When it is due, in thousand millionths of a second. It never runs backwards
        /// among the pictures of a turn, nor among its sound or its bytes.
        time: u64,
        /// What it is.
        piece: Piece,
    },
    /// A piece from before the last jump. Its place goes straight back.
    Old(u8),
    /// The film or the song is over.
    End,
    /// A number whose meaning the app knows.
    Note {
        /// What the number is about.
        about: u8,
        /// The number, which may be anything.
        value: u64,
    },
    /// A word from before the last jump, with nothing to do.
    Nothing,
}

/// What the window knows about its memory and the locked process.
#[derive(Clone, Debug)]
pub struct Desk {
    /// The places that the locked process may fill.
    out: Places,
    count: u8,
    /// How many bytes a place has.
    size: usize,
    turn: u32,
    /// When the last picture, the last sound and the last bytes were due. Several threads
    /// send them, so each has its own order.
    last: [u64; 3],
    ended: bool,
    idle: u32,
    broken: Option<Wrong>,
}

impl Desk {
    /// All `count` places of `size` bytes are with the locked process.
    #[must_use]
    pub fn new(count: u8, size: usize) -> Self {
        Self {
            out: Places::first(count),
            count,
            size,
            turn: 0,
            last: [0; 3],
            ended: false,
            idle: 0,
            broken: None,
        }
    }

    /// Take in a record.
    ///
    /// # Errors
    ///
    /// When the record breaks a rule. From then on every record is refused.
    pub fn hear(&mut self, bytes: &[u8; WORD]) -> Result<News, Wrong> {
        if let Some(wrong) = self.broken {
            return Err(wrong);
        }
        let news = Word::read(bytes).and_then(|(word, turn)| self.judge(word, turn));
        self.broken = news.err();
        news
    }

    fn judge(&mut self, word: Word, turn: u32) -> Result<News, Wrong> {
        if turn > self.turn {
            return Err(Wrong::Turn);
        }
        let now = turn == self.turn;
        let wanted = now && matches!(word, Word::Piece { .. });
        self.idle = if wanted { 0 } else { self.idle + 1 };
        if self.idle > PATIENCE {
            return Err(Wrong::Flood);
        }
        match word {
            Word::Piece { place, time, piece } => {
                self.piece(place, now.then_some(time), piece)?;
                Ok(if now {
                    News::Piece { place, time, piece }
                } else {
                    News::Old(place)
                })
            }
            _ if !now => Ok(News::Nothing),
            Word::End => {
                self.ended = true;
                Ok(News::End)
            }
            Word::Note { about, value } => Ok(News::Note { about, value }),
        }
    }

    /// The place changes hands. `time` is nothing for a piece of an older turn.
    fn piece(&mut self, place: u8, time: Option<u64>, piece: Piece) -> Result<(), Wrong> {
        let fits = piece.bytes().is_some_and(|bytes| bytes <= self.size);
        let there = self.out.has(place);
        let last = &mut self.last[piece.kind()];
        let next = time.unwrap_or(*last);
        if taken(fits, there, time.is_some(), self.ended, next >= *last) {
            *last = next;
            self.out.take(place);
            return Ok(());
        }
        Err(match (fits, there) {
            (false, _) => Wrong::Shape,
            (_, false) => Wrong::Place,
            _ => Wrong::Time,
        })
    }

    /// The window does not need the place any more. False when it did not have it.
    pub fn give_back(&mut self, place: u8) -> bool {
        place < self.count && self.out.put(place)
    }

    /// Begin a new turn, as after a jump, and name it. Only the window can do this, so the
    /// patience with old records may begin again.
    pub fn new_turn(&mut self) -> u32 {
        self.turn = self.turn.saturating_add(1);
        (self.last, self.ended, self.idle) = ([0; 3], false, 0);
        self.turn
    }
}

#[cfg(test)]
mod tests {
    use super::super::words::{Bytes, Picture, Points, Samples, Sound};
    use super::*;

    const TITLE: Piece = Piece::Bytes(Bytes { about: 1, length: 9 });
    /// 400 bytes of sound.
    const PIECE: Piece = Piece::Sound(Sound {
        samples: Samples::S16,
        channels: 2,
        rate: 48_000,
        frames: 100,
    });

    fn piece(place: u8, time: u64, turn: u32) -> [u8; WORD] {
        Word::Piece {
            place,
            time,
            piece: PIECE,
        }
        .write(turn)
    }

    #[test]
    fn a_place_is_used_again_only_after_it_came_back() {
        let mut desk = Desk::new(2, 400);
        assert_eq!(
            desk.hear(&piece(1, 5, 0)),
            Ok(News::Piece {
                place: 1,
                time: 5,
                piece: PIECE
            })
        );
        assert!(!desk.give_back(0), "the window never had it");
        assert!(desk.give_back(1) && !desk.give_back(1) && !desk.give_back(2) && !desk.give_back(255));
        assert!(desk.hear(&piece(1, 5, 0)).is_ok());
        assert_eq!(desk.hear(&piece(1, 6, 0)), Err(Wrong::Place));
        assert_eq!(desk.hear(&piece(0, 7, 0)), Err(Wrong::Place), "it stays broken");
    }

    #[test]
    fn each_rule_ends_the_film() {
        let wrong = |bytes, why| assert_eq!(Desk::new(2, 400).hear(&bytes), Err(why));
        wrong(piece(2, 0, 0), Wrong::Place);
        wrong(piece(255, 0, 0), Wrong::Place);
        wrong(piece(0, 0, 1), Wrong::Turn);
        wrong(Word::End.write(1), Wrong::Turn);
        wrong([9; WORD], Wrong::Word);
        assert_eq!(Desk::new(2, 399).hear(&piece(0, 0, 0)), Err(Wrong::Shape));
        let mut desk = Desk::new(2, 400);
        assert!(desk.hear(&piece(0, 9, 0)).is_ok());
        assert_eq!(desk.hear(&piece(1, 8, 0)), Err(Wrong::Time));
        let mut desk = Desk::new(2, 400);
        assert_eq!(desk.hear(&Word::End.write(0)), Ok(News::End));
        assert_eq!(
            desk.hear(&piece(1, 8, 0)),
            Err(Wrong::Time),
            "nothing comes after the end"
        );
    }

    #[test]
    fn after_a_jump_time_may_go_back_and_old_pieces_do_not_count() {
        let mut desk = Desk::new(3, 400);
        assert!(desk.hear(&piece(0, 100, 0)).is_ok());
        assert!(desk.hear(&Word::End.write(0)).is_ok());
        assert_eq!(desk.new_turn(), 1);
        assert_eq!(desk.hear(&piece(1, 200, 0)), Ok(News::Old(1)));
        assert_eq!(desk.hear(&Word::End.write(0)), Ok(News::Nothing));
        assert_eq!(
            desk.hear(&Word::Note { about: 1, value: 2 }.write(0)),
            Ok(News::Nothing)
        );
        assert_eq!(
            desk.hear(&piece(2, 50, 1)),
            Ok(News::Piece {
                place: 2,
                time: 50,
                piece: PIECE
            })
        );
        assert_eq!(
            desk.hear(&piece(1, 300, 0)),
            Err(Wrong::Place),
            "also an old piece needs a place"
        );
        let mut desk = Desk::new(1, 400);
        desk.new_turn();
        assert_eq!(desk.hear(&Word::End.write(1)), Ok(News::End));
        assert_eq!(
            desk.hear(&piece(0, 0, 0)),
            Ok(News::Old(0)),
            "it was sent before the end"
        );
    }

    #[test]
    fn words_without_a_piece_may_not_go_on_for_ever() {
        for turn in [0, 1] {
            let mut desk = Desk::new(1, 400);
            if turn > 0 {
                desk.new_turn();
            }
            let note = Word::Note { about: 1, value: 2 }.write(0);
            assert!((0..PATIENCE).all(|_| desk.hear(&note).is_ok()));
            assert_eq!(desk.hear(&note), Err(Wrong::Flood));
        }
        let mut desk = Desk::new(1, 400);
        for time in 0..2 * u64::from(PATIENCE) {
            assert!(desk.hear(&Word::Note { about: 1, value: 2 }.write(0)).is_ok());
            assert!(desk.hear(&piece(0, time, 0)).is_ok() && desk.give_back(0));
        }
    }

    #[test]
    fn places_are_a_set() {
        assert_eq!(
            (Places::first(0), Places::first(32).0, Places::first(200).0),
            (Places(0), u32::MAX, u32::MAX)
        );
        let mut places = Places::first(2);
        assert!(places.has(1) && !places.has(2) && !places.has(32) && !places.has(255));
        assert!(!places.put(1) && !places.put(32) && places.put(31));
        assert_eq!([(); 4].map(|()| places.take_any()), [Some(0), Some(1), Some(31), None]);
        assert!(!places.take(0) && !places.take(77));
    }

    /// 384 bytes of picture.
    const PICTURE: Piece = Piece::Picture(Picture {
        points: Points::Nv12,
        width: 16,
        height: 16,
        row: 16,
        colours: [1, 1, 1, 0],
    });

    #[test]
    fn old_pieces_may_not_go_on_for_ever() {
        let mut desk = Desk::new(1, 400);
        for _ in 0..3 {
            desk.new_turn(); // the window asked for it, so the patience begins again
            for _ in 0..PATIENCE {
                assert_eq!(desk.hear(&piece(0, 0, 0)), Ok(News::Old(0)));
                assert!(desk.give_back(0));
            }
        }
        assert_eq!(desk.hear(&piece(0, 0, 0)), Err(Wrong::Flood));
    }

    #[test]
    fn pictures_sound_and_bytes_each_have_their_own_time() {
        let other = |piece, time| Word::Piece { place: 0, time, piece }.write(0);
        let (picture, title) = (|time| other(PICTURE, time), |time| other(TITLE, time));
        for (record, right) in [
            (picture(10), true),
            (picture(9), false),
            (piece(0, 20, 0), true),
            (piece(0, 19, 0), false),
            (title(5), true),
            (title(4), false),
        ] {
            let mut desk = Desk::new(1, 400);
            for before in [piece(0, 20, 0), picture(10), title(5)] {
                assert!(desk.hear(&before).is_ok() && desk.give_back(0));
            }
            assert_eq!(desk.hear(&record).err(), (!right).then_some(Wrong::Time));
        }
    }

    /// Bytes by chance, most of them close to real words. Whatever comes, the places add up,
    /// a piece is never larger than its place, and time never goes back.
    #[test]
    fn a_million_strange_records_never_confuse_the_window() {
        let mut state = 5_u64;
        let mut chance = move |end: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % end
        };
        let (mut heard, mut refused) = (0, 0);
        for _ in 0..50_000 {
            let (mut desk, mut held, mut last) = (Desk::new(4, 400), Vec::new(), [0; 3]);
            let mut turn = 0;
            for _ in 0..20 {
                let place = (0..4).find(|place| !held.contains(place)).unwrap_or(0);
                let strange = chance(12);
                let place = if strange == 0 { chance(6) as u8 } else { place };
                let named = if strange == 1 { chance(4) as u32 } else { turn };
                let kind = chance(3) as usize;
                let time = last[kind] + chance(3);
                let piece = [PICTURE, PIECE, TITLE][kind];
                let mut bytes = Word::Piece { place, time, piece }.write(named);
                if strange == 2 {
                    bytes[chance(32) as usize] = chance(256) as u8;
                }
                if strange == 3 {
                    bytes = Word::Note {
                        about: 1,
                        value: chance(9),
                    }
                    .write(named);
                }
                match desk.hear(&bytes) {
                    Ok(News::Piece { place, time, piece }) => {
                        let kind = piece.kind();
                        assert!(!held.contains(&place) && place < 4 && time >= last[kind]);
                        assert!(piece.bytes().unwrap() <= 400);
                        (last[kind], heard) = (time, heard + 1);
                        held.push(place);
                    }
                    Ok(News::Old(place)) => assert!(!held.contains(&place) && desk.give_back(place)),
                    Ok(_) => {}
                    Err(why) => {
                        refused += 1;
                        assert_eq!(desk.hear(&bytes), Err(why));
                        break;
                    }
                }
                if chance(3) > 0 && !held.is_empty() {
                    assert!(desk.give_back(held.swap_remove(chance(held.len() as u64) as usize)));
                }
                if chance(9) == 0 {
                    (turn, last) = (desk.new_turn(), [0; 3]);
                }
            }
        }
        assert!(heard > 50_000 && refused > 10_000, "{heard} {refused}");
    }
}
