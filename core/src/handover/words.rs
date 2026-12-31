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
/// The most bytes in one piece of them.
pub const LONGEST: u32 = 1 << 24;

/// The kind that all pictures have, wherever they are. See [`Piece::kind`].
pub(crate) const PICTURES: usize = 0;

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
    /// Blue, green, red and how much covers what is below, a byte each, in one part. The
    /// colours are multiplied with the last one already. For pages and photos.
    Bgra,
}

impl Points {
    /// The bytes in a row of the parts that hold only colour, and the rows of the first and the second of them.
    fn colour_parts(self, row: usize, half: usize) -> (usize, usize, usize) {
        match self {
            Self::I420 => (row / 2, half, half),
            Self::Nv12 | Self::P010 => (row, half, 0),
            Self::Bgra => (row, 0, 0),
        }
    }

    /// The fewest bytes from one row of light to the next. Nothing when no number is so large.
    pub(super) fn least(self, width: u32) -> Option<u32> {
        // Where the colours are for two points together, half a point more still needs its colour.
        let pairs = width.checked_next_multiple_of(2)?;
        match self {
            Self::Nv12 | Self::I420 => Some(pairs),
            Self::P010 => pairs.checked_mul(2),
            Self::Bgra => width.checked_mul(4),
        }
    }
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
    /// Whether the numbers can be those of a picture.
    fn is_a_picture(&self) -> bool {
        let sizes = 1..=LARGEST;
        let row = |least| self.row % 2 == 0 && (least..=4 * LARGEST).contains(&self.row);
        self.points.least(self.width).is_some_and(row) && sizes.contains(&self.width) && sizes.contains(&self.height)
    }

    /// The parts of the picture, one directly after the other. One that is not there is empty.
    ///
    /// Nothing when the numbers make no picture.
    #[must_use]
    pub fn parts(&self) -> Option<[Part; 3]> {
        if !self.is_a_picture() {
            return None;
        }
        let (row, rows) = (self.row as usize, self.height as usize);
        let light = row * rows;
        let (colour, second, third) = self.points.colour_parts(row, rows.div_ceil(2));
        let part = |start, row, rows| Part { start, row, rows };
        Some([
            part(0, row, rows),
            part(light, colour, second),
            part(light + colour * second, colour, third),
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

/// Bytes that are neither: the words under a film, a title, the sizes of many pages.
///
/// They may be anything, so the app reads them as it would read a file of a stranger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bytes {
    /// What they are about. The app knows the numbers.
    pub about: u8,
    /// How many there are.
    pub length: u32,
}

/// What is in a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A picture.
    Picture(Picture),
    /// A piece of sound.
    Sound(Sound),
    /// Other bytes.
    Bytes(Bytes),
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
            Self::Bytes(bytes) => (1..=LONGEST).contains(&bytes.length).then_some(bytes.length as usize),
        }
    }

    /// Each kind has its own order of time.
    pub(crate) const fn kind(&self) -> usize {
        match self {
            Self::Picture(_) => PICTURES,
            Self::Sound(_) => 1,
            Self::Bytes(_) => 2,
        }
    }
}

/// What the window has of a buffer of the graphics card. See [`super::card`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buffer {
    /// It came before.
    Known,
    /// It comes now, and its number stands for it from here on.
    New,
    /// It comes now, and none of those from before is used again.
    First,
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
    /// A picture is in this buffer of the graphics card, due at this time.
    Card {
        /// The number of the buffer.
        place: u8,
        /// The time in the film.
        time: u64,
        /// Whether the window has the buffer already.
        buffer: Buffer,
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
            Self::Card { place, time, buffer } => {
                (out[0], out[1], out[2]) = (6, place, buffer as u8);
                out[8..16].copy_from_slice(&time.to_le_bytes());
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
            1 | 2 | 5 => Self::Piece {
                place: bytes[1],
                time: long(bytes, 8),
                piece: read_piece(bytes)?,
            },
            3 => Self::End,
            4 => Self::Note {
                about: bytes[1],
                value: long(bytes, 8),
            },
            6 => Self::Card {
                place: bytes[1],
                time: long(bytes, 8),
                buffer: *[Buffer::Known, Buffer::New, Buffer::First]
                    .get(usize::from(bytes[2]))
                    .ok_or(Wrong::Word)?,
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
        Piece::Bytes(bytes) => (5, 0, bytes.about, [bytes.length, 0, 0], [0; 4]),
    };
    (out[0], out[2], out[3]) = (kind, form, channels);
    for (at, number) in (16..).step_by(4).zip(numbers) {
        out[at..at + 4].copy_from_slice(&number.to_le_bytes());
    }
    out[28..].copy_from_slice(&colours);
}

fn read_piece(bytes: &[u8; WORD]) -> Result<Piece, Wrong> {
    let numbers = [short(bytes, 16), short(bytes, 20), short(bytes, 24)];
    let piece = if bytes[0] == 5 {
        Piece::Bytes(Bytes {
            about: bytes[3],
            length: numbers[0],
        })
    } else if bytes[0] == 1 {
        let colours = [bytes[28], bytes[29], bytes[30], bytes[31]];
        if !known(colours) {
            return Err(Wrong::Shape);
        }
        let points = [Points::Nv12, Points::P010, Points::I420, Points::Bgra];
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
pub(super) fn known([primaries, transfer, matrix, full]: [u8; 4]) -> bool {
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
    /// The window does not need this buffer of the graphics card any more.
    FreeCard(u8),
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
            Self::FreeCard(place) => (4, place, 0),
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
            4 => Self::FreeCard(bytes[1]),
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

pub(super) fn short(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(std::array::from_fn(|next| bytes[at + next]))
}

pub(super) fn long(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(std::array::from_fn(|next| bytes[at + next]))
}

#[cfg(test)]
mod tests;
