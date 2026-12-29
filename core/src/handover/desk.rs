// SPDX-License-Identifier: MIT OR Apache-2.0
//! Who has which place, and what the window believes.
//!
//! Like the words, this is pure: it holds numbers and touches nothing.

use super::taken::taken;
use super::words::{Buffer, PICTURES, Piece, WORD, Word, Wrong};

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
    /// A picture in a buffer of the graphics card. The window has the buffer now.
    Card {
        /// The number of the buffer.
        place: u8,
        /// When it is due. The order is that of the other pictures.
        time: u64,
        /// Whether the buffer itself comes now.
        buffer: Buffer,
    },
    /// A piece from before the last jump. Its place goes straight back.
    Old(u8),
    /// The same for a buffer of the graphics card. It is taken in if it comes now.
    OldCard(u8, Buffer),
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
    /// The buffers of the graphics card that the locked process may fill.
    cards: Places,
    card_count: u8,
    /// The buffers that the window has seen.
    known: Places,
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
            cards: Places::default(),
            card_count: 0,
            known: Places::default(),
            turn: 0,
            last: [0; 3],
            ended: false,
            idle: 0,
            broken: None,
        }
    }

    /// From now on pictures may also stay in buffers of the graphics card. Call it before
    /// the first record.
    pub fn open_cards(&mut self) {
        (self.cards, self.card_count) = (Places::first(MOST), MOST);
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
        self.count_idle(now && matches!(word, Word::Piece { .. } | Word::Card { .. }))?;
        match word {
            Word::Piece { place, time, piece } => self.piece(place, now.then_some(time), piece),
            Word::Card { place, time, buffer } => self.card(place, now.then_some(time), buffer),
            _ if !now => Ok(News::Nothing),
            Word::End => {
                self.ended = true;
                Ok(News::End)
            }
            Word::Note { about, value } => Ok(News::Note { about, value }),
        }
    }

    fn count_idle(&mut self, wanted: bool) -> Result<(), Wrong> {
        self.idle = if wanted { 0 } else { self.idle + 1 };
        if self.idle > PATIENCE {
            Err(Wrong::Flood)
        } else {
            Ok(())
        }
    }

    /// The place changes hands. `time` is nothing for a piece of an older turn.
    fn piece(&mut self, place: u8, time: Option<u64>, piece: Piece) -> Result<News, Wrong> {
        let fits = piece.bytes().is_some_and(|bytes| bytes <= self.size);
        let there = self.out.has(place);
        if self.on_time(fits, there, piece.kind(), time) {
            self.out.take(place);
            return Ok(time.map_or(News::Old(place), |time| News::Piece { place, time, piece }));
        }
        Err(match (fits, there) {
            (false, _) => Wrong::Shape,
            (_, false) => Wrong::Place,
            _ => Wrong::Time,
        })
    }

    /// The same for a buffer of the graphics card, which must have come before or come now.
    fn card(&mut self, place: u8, time: Option<u64>, buffer: Buffer) -> Result<News, Wrong> {
        let fits = buffer != Buffer::Known || self.known.has(place);
        let there = self.cards.has(place);
        if !self.on_time(fits, there, PICTURES, time) {
            return Err(if fits && there { Wrong::Time } else { Wrong::Place });
        }
        self.cards.take(place);
        if buffer == Buffer::First {
            self.known = Places::default();
        }
        self.known.put(place);
        Ok(time.map_or(News::OldCard(place, buffer), |time| News::Card { place, time, buffer }))
    }

    /// Whether the window takes it. Its time is then the last one of its kind.
    fn on_time(&mut self, fits: bool, there: bool, kind: usize, time: Option<u64>) -> bool {
        let last = &mut self.last[kind];
        let next = time.unwrap_or(*last);
        let taken = taken(fits, there, time.is_some(), self.ended, next >= *last);
        if taken {
            *last = next;
        }
        taken
    }

    /// The window does not need the place any more. False when it did not have it.
    pub fn give_back(&mut self, place: u8) -> bool {
        place < self.count && self.out.put(place)
    }

    /// The window does not need the buffer any more. False when it did not have it.
    pub fn give_back_card(&mut self, place: u8) -> bool {
        place < self.card_count && self.cards.put(place)
    }

    /// The buffer that came with a record was not right. Nothing more is heard.
    pub fn refuse(&mut self, wrong: Wrong) {
        self.broken.get_or_insert(wrong);
    }

    /// The turn that the window has begun last.
    #[must_use]
    pub fn turn(&self) -> u32 {
        self.turn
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
mod tests;
