// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words between a locked process and its window.
//!
//! Only numbers, in records of a fixed length, and no file, socket or memory: whatever
//! bytes come in, [`Word::read`] answers with a word that makes sense or with [`Wrong`].

use std::fmt;

/// The length of a record from the locked process.
pub const WORD: usize = 32;
/// The length of a record from the window.
pub const ORDER: usize = 16;
/// The largest width and height of a picture.
pub const LARGEST: u32 = 16_384;

/// Why the window stops listening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// A record, or a part of it, that does not exist.
    Word,
    /// A picture or a sound that cannot be, or that is larger than its place.
    Shape,
    /// A place that does not exist or that the window still holds.
    Place,
    /// A turn that the window has not begun.
    Turn,
    /// A time before the one that was already there.
    Time,
    /// Many records with nothing to show or to play.
    Flood,
}

impl fmt::Display for Wrong {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Word => "the reading process sent something unknown",
            Self::Shape => "the reading process sent an impossible picture or sound",
            Self::Place => "the reading process used a place that is taken",
            Self::Turn => "the reading process is ahead of the window",
            Self::Time => "the reading process went back in time",
            Self::Flood => "the reading process sends without an end",
        })
    }
}

impl std::error::Error for Wrong {}

/// How the points of a picture are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Points {
    /// Light in one part, both colours together in a second one of half the height, 8 bits.
    Nv12,
    /// The same with 10 bits, each in two bytes.
    P010,
    /// Light and the two colours in three parts, 8 bits.
    I420,
}

/// A picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    /// How its points are kept.
    pub points: Points,
    /// Points from left to right.
    pub width: u32,
    /// Points from top to bottom.
    pub height: u32,
    /// Bytes from one row of light to the next. It is even.
    pub row: u32,
    /// What the colours mean: primaries, transfer, matrix (numbers of ITU-T H.273), full range.
    pub colours: [u8; 4],
}

/// One part of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// Bytes from the start of the picture.
    pub start: usize,
    /// Bytes from one row to the next.
    pub row: usize,
    /// How many rows there are.
    pub rows: usize,
}

impl Picture {
    /// The parts of the picture, one directly after the other. A third one that is not there is empty.
    ///
    /// Nothing when the numbers make no picture.
    #[must_use]
    pub fn parts(&self) -> Option<[Part; 3]> {
        let sizes = 1..=LARGEST;
        let bytes = if self.points == Points::P010 { 2 } else { 1 };
        // Half a point more to the right still needs its colour.
        let least = self.width.checked_next_multiple_of(2)?.checked_mul(bytes)?;
        let fits = sizes.contains(&self.width)
            && sizes.contains(&self.height)
            && self.row % 2 == 0
            && (least..=4 * LARGEST).contains(&self.row);
        if !fits {
            return None;
        }
        let (row, rows) = (self.row as usize, self.height as usize);
        let (light, half) = (row * rows, rows.div_ceil(2));
        let (colour, third) = match self.points {
            Points::I420 => (row / 2, half),
            Points::Nv12 | Points::P010 => (row, 0),
        };
        let part = |start, row, rows| Part { start, row, rows };
        Some([
            part(0, row, rows),
            part(light, colour, half),
            part(light + colour * half, colour, third),
        ])
    }
}

/// How one value of a sound is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Samples {
    /// A whole number of 16 bits.
    S16,
    /// A number with a point, of 32 bits.
    F32,
}

/// A piece of sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sound {
    /// How its values are kept.
    pub samples: Samples,
    /// Values beside each other, one for each speaker.
    pub channels: u8,
    /// Values after each other in a second.
    pub rate: u32,
    /// Values after each other in this piece.
    pub frames: u32,
}

/// What is in a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A picture.
    Picture(Picture),
    /// A piece of sound.
    Sound(Sound),
}

impl Piece {
    /// How many bytes it takes. Nothing when its numbers make no sense.
    #[must_use]
    pub fn bytes(&self) -> Option<usize> {
        match self {
            Self::Picture(picture) => {
                let [.., colour, last] = picture.parts()?;
                Some((colour.start + colour.row * colour.rows).max(last.start + last.row * last.rows))
            }
            Self::Sound(sound) => {
                let fits = (1..=8).contains(&sound.channels)
                    && (8_000..=384_000).contains(&sound.rate)
                    && (1..=384_000).contains(&sound.frames);
                let bytes = if sound.samples == Samples::S16 { 2 } else { 4 };
                fits.then(|| sound.frames as usize * usize::from(sound.channels) * bytes)
            }
        }
    }
}

/// What the locked process says. Every word names the turn it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// A piece is in this place, due at this time in thousand millionths of a second.
    Piece {
        /// The place in the memory.
        place: u8,
        /// The time in the film or the song.
        time: u64,
        /// What it is.
        piece: Piece,
    },
    /// The film or the song is over.
    End,
    /// A number whose meaning the app knows. Whoever reads it must check it.
    Note {
        /// What the number is about.
        about: u8,
        /// The number.
        value: u64,
    },
}

impl Word {
    /// Put the word into bytes.
    #[must_use]
    pub fn write(&self, turn: u32) -> [u8; WORD] {
        let mut out = [0; WORD];
        out[4..8].copy_from_slice(&turn.to_le_bytes());
        match *self {
            Self::Piece { place, time, piece } => {
                out[1] = place;
                out[8..16].copy_from_slice(&time.to_le_bytes());
                write_piece(&piece, &mut out);
            }
            Self::End => out[0] = 3,
            Self::Note { about, value } => {
                (out[0], out[1]) = (4, about);
                out[8..16].copy_from_slice(&value.to_le_bytes());
            }
        }
        out
    }

    /// Read a word and its turn from bytes that may be anything.
    ///
    /// # Errors
    ///
    /// When no word looks like this, or when its picture or sound cannot be.
    pub fn read(bytes: &[u8; WORD]) -> Result<(Self, u32), Wrong> {
        let word = match bytes[0] {
            1 | 2 => Self::Piece {
                place: bytes[1],
                time: long(bytes, 8),
                piece: read_piece(bytes)?,
            },
            3 => Self::End,
            4 => Self::Note {
                about: bytes[1],
                value: long(bytes, 8),
            },
            _ => return Err(Wrong::Word),
        };
        let turn = short(bytes, 4);
        // Bytes that mean nothing must be 0, so that each word has one form only.
        if word.write(turn) == *bytes {
            Ok((word, turn))
        } else {
            Err(Wrong::Word)
        }
    }
}

fn write_piece(piece: &Piece, out: &mut [u8; WORD]) {
    let (kind, form, channels, numbers, colours) = match piece {
        Piece::Picture(picture) => {
            let numbers = [picture.width, picture.height, picture.row];
            (1, picture.points as u8, 0, numbers, picture.colours)
        }
        Piece::Sound(sound) => (
            2,
            sound.samples as u8,
            sound.channels,
            [sound.frames, sound.rate, 0],
            [0; 4],
        ),
    };
    (out[0], out[2], out[3]) = (kind, form, channels);
    for (at, number) in (16..).step_by(4).zip(numbers) {
        out[at..at + 4].copy_from_slice(&number.to_le_bytes());
    }
    out[28..].copy_from_slice(&colours);
}

fn read_piece(bytes: &[u8; WORD]) -> Result<Piece, Wrong> {
    let numbers = [short(bytes, 16), short(bytes, 20), short(bytes, 24)];
    let piece = if bytes[0] == 1 {
        let colours = [bytes[28], bytes[29], bytes[30], bytes[31]];
        if !known(colours) {
            return Err(Wrong::Shape);
        }
        let points = [Points::Nv12, Points::P010, Points::I420];
        Piece::Picture(Picture {
            points: *points.get(usize::from(bytes[2])).ok_or(Wrong::Word)?,
            width: numbers[0],
            height: numbers[1],
            row: numbers[2],
            colours,
        })
    } else {
        Piece::Sound(Sound {
            samples: *[Samples::S16, Samples::F32]
                .get(usize::from(bytes[2]))
                .ok_or(Wrong::Word)?,
            channels: bytes[3],
            frames: numbers[0],
            rate: numbers[1],
        })
    };
    piece.bytes().map(|_| piece).ok_or(Wrong::Shape)
}

/// Whether films use these colours. 2 stands for "not said".
fn known([primaries, transfer, matrix, full]: [u8; 4]) -> bool {
    matches!(primaries, 1 | 2 | 5 | 6 | 9 | 12)
        && matches!(transfer, 1 | 2 | 6 | 13 | 14 | 15 | 16 | 18)
        && matches!(matrix, 1 | 2 | 5 | 6 | 9)
        && full <= 1
}

/// What the window says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// The window does not need this place any more.
    Free(u8),
    /// A new turn begins, as after a jump in the film. What belongs to older turns is not wanted.
    Turn(u32),
    /// A number whose meaning the app knows.
    Note {
        /// What the number is about.
        about: u8,
        /// The number.
        value: u64,
    },
}

impl Order {
    /// Put the order into bytes.
    #[must_use]
    pub fn write(&self) -> [u8; ORDER] {
        let (kind, about, value) = match *self {
            Self::Free(place) => (1, place, 0),
            Self::Turn(turn) => (2, 0, u64::from(turn)),
            Self::Note { about, value } => (3, about, value),
        };
        let mut out = [0; ORDER];
        (out[0], out[1]) = (kind, about);
        out[8..].copy_from_slice(&value.to_le_bytes());
        out
    }

    /// Read an order.
    ///
    /// # Errors
    ///
    /// When no order looks like this.
    pub fn read(bytes: &[u8; ORDER]) -> Result<Self, Wrong> {
        let value = long(bytes, 8);
        let order = match bytes[0] {
            1 => Self::Free(bytes[1]),
            2 => Self::Turn(short(bytes, 8)),
            3 => Self::Note { about: bytes[1], value },
            _ => return Err(Wrong::Word),
        };
        if order.write() == *bytes {
            Ok(order)
        } else {
            Err(Wrong::Word)
        }
    }
}

fn short(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(std::array::from_fn(|next| bytes[at + next]))
}

fn long(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(std::array::from_fn(|next| bytes[at + next]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILM: Picture = Picture {
        points: Points::Nv12,
        width: 1919,
        height: 1079,
        row: 1920,
        colours: [1, 1, 1, 0],
    };
    const SONG: Sound = Sound {
        samples: Samples::F32,
        channels: 2,
        rate: 48_000,
        frames: 1024,
    };

    fn piece(piece: Piece) -> Word {
        Word::Piece {
            place: 3,
            time: u64::MAX - 1,
            piece,
        }
    }

    #[test]
    fn a_word_that_is_written_is_read_again() {
        let mut other = FILM;
        (other.points, other.row, other.colours) = (Points::P010, 4096, [9, 16, 9, 1]);
        let small = Sound {
            samples: Samples::S16,
            channels: 1,
            rate: 8000,
            frames: 1,
        };
        let words = [
            piece(Piece::Picture(FILM)),
            piece(Piece::Picture(other)),
            piece(Piece::Picture(Picture {
                points: Points::I420,
                ..FILM
            })),
            piece(Piece::Sound(SONG)),
            piece(Piece::Sound(small)),
            Word::End,
            Word::Note {
                about: 255,
                value: u64::MAX,
            },
        ];
        for word in words {
            assert_eq!(Word::read(&word.write(7)), Ok((word, 7)));
        }
        for order in [
            Order::Free(9),
            Order::Turn(u32::MAX),
            Order::Note { about: 1, value: 5 },
        ] {
            assert_eq!(Order::read(&order.write()), Ok(order));
        }
    }

    #[test]
    fn a_byte_that_means_nothing_must_be_zero() {
        // For each word the bytes that it does not use.
        let picture = piece(Piece::Picture(FILM)).write(1);
        let sound = piece(Piece::Sound(SONG)).write(1);
        let note = Word::Note { about: 1, value: 1 }.write(1);
        let end = Word::End.write(1);
        let mut tried = 0;
        for (word, free) in [
            (picture, vec![3]),
            (sound, (24..32).collect()),
            (note, [2, 3].into_iter().chain(16..32).collect()),
            (end, (1..4).chain(8..32).collect()),
        ] {
            for at in free {
                let mut wrong = word;
                wrong[at] = 1;
                assert_eq!(Word::read(&wrong), Err(Wrong::Word), "{} {at}", word[0]);
                tried += 1;
            }
        }
        assert_eq!(tried, 1 + 8 + 18 + 27);
        for (order, free) in [
            (Order::Free(1), 2..16),
            (Order::Turn(1), 12..16),
            (Order::Note { about: 1, value: 1 }, 2..8),
        ] {
            for at in free {
                let mut wrong = order.write();
                wrong[at] = 1;
                assert_eq!(Order::read(&wrong), Err(Wrong::Word), "{order:?} {at}");
            }
        }
    }

    #[test]
    fn unknown_kinds_and_forms_are_refused() {
        for kind in [0].into_iter().chain(5..=255) {
            let mut word = Word::End.write(0);
            word[0] = kind;
            assert_eq!(Word::read(&word), Err(Wrong::Word));
        }
        for kind in [0].into_iter().chain(4..=255) {
            let mut order = Order::Free(0).write();
            order[0] = kind;
            assert_eq!(Order::read(&order), Err(Wrong::Word));
        }
        for (word, first) in [(piece(Piece::Picture(FILM)), 3), (piece(Piece::Sound(SONG)), 2)] {
            for form in first..=255 {
                let mut bytes = word.write(0);
                bytes[2] = form;
                assert_eq!(Word::read(&bytes), Err(Wrong::Word));
            }
        }
    }

    #[test]
    fn a_picture_that_cannot_be_is_refused() {
        let wrong = |change: fn(&mut Picture)| {
            let mut picture = FILM;
            change(&mut picture);
            assert_eq!(
                Word::read(&piece(Piece::Picture(picture)).write(0)),
                Err(Wrong::Shape),
                "{picture:?}"
            );
        };
        wrong(|picture| picture.width = 0);
        wrong(|picture| picture.height = 0);
        wrong(|picture| (picture.width, picture.row) = (LARGEST + 1, 4 * LARGEST));
        wrong(|picture| picture.height = LARGEST + 1);
        wrong(|picture| picture.width = u32::MAX);
        wrong(|picture| picture.height = u32::MAX);
        wrong(|picture| picture.row = 1918);
        wrong(|picture| picture.row = 1921);
        wrong(|picture| picture.row = 4 * LARGEST + 2);
        wrong(|picture| picture.points = Points::P010); // two bytes for each point do not fit into the row
        wrong(|picture| picture.colours = [3, 1, 1, 0]);
        wrong(|picture| picture.colours = [1, 3, 1, 0]);
        wrong(|picture| picture.colours = [1, 1, 3, 0]);
        wrong(|picture| picture.colours = [1, 1, 1, 2]);
    }

    #[test]
    fn a_sound_that_cannot_be_is_refused() {
        let wrong = |change: fn(&mut Sound)| {
            let mut sound = SONG;
            change(&mut sound);
            assert_eq!(
                Word::read(&piece(Piece::Sound(sound)).write(0)),
                Err(Wrong::Shape),
                "{sound:?}"
            );
        };
        wrong(|sound| sound.channels = 0);
        wrong(|sound| sound.channels = 9);
        wrong(|sound| sound.rate = 7_999);
        wrong(|sound| sound.rate = 384_001);
        wrong(|sound| sound.frames = 0);
        wrong(|sound| sound.frames = u32::MAX);
    }

    #[test]
    fn the_parts_of_a_picture_follow_each_other() {
        let starts = |points, width, height, row| {
            let picture = Picture {
                points,
                width,
                height,
                row,
                colours: [2, 2, 2, 0],
            };
            let parts = picture.parts().unwrap();
            (
                parts.map(|part| (part.start, part.row, part.rows)),
                Piece::Picture(picture).bytes().unwrap(),
            )
        };
        assert_eq!(starts(Points::Nv12, 4, 4, 6), ([(0, 6, 4), (24, 6, 2), (36, 6, 0)], 36));
        assert_eq!(starts(Points::P010, 3, 3, 8), ([(0, 8, 3), (24, 8, 2), (40, 8, 0)], 40));
        assert_eq!(starts(Points::I420, 3, 3, 4), ([(0, 4, 3), (12, 2, 2), (16, 2, 2)], 20));
        let largest = starts(Points::I420, LARGEST, LARGEST, 4 * LARGEST).1;
        assert_eq!(largest, 4 * 16_384 * 16_384 * 3 / 2);
        assert_eq!(Piece::Sound(SONG).bytes(), Some(1024 * 2 * 4));
        assert_eq!(
            Piece::Sound(Sound {
                samples: Samples::S16,
                ..SONG
            })
            .bytes(),
            Some(1024 * 2 * 2)
        );
    }

    #[test]
    fn every_fault_has_its_own_words() {
        let all = [
            Wrong::Word,
            Wrong::Shape,
            Wrong::Place,
            Wrong::Turn,
            Wrong::Time,
            Wrong::Flood,
        ];
        let mut said: Vec<String> = all.iter().map(ToString::to_string).collect();
        said.sort();
        said.dedup();
        assert_eq!(said.len(), all.len());
    }
}
