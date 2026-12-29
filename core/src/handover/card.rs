// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pictures that stay in the memory of the graphics card.
//!
//! A decoder on the card writes into a few buffers of its own, again and again. The window
//! can draw from the same buffers, so nothing is copied. Each buffer goes to the window
//! once, with a [`Card`] that says how the picture lies in it. After that a number is enough.
//!
//! This part is pure as well: numbers in, numbers out.

use super::words::{LARGEST, Points, Wrong, known, long, short};

/// The length of the record that comes with a buffer.
pub const CARD: usize = 56;
/// The most planes a buffer can have.
pub const PLANES: usize = 4;

/// One part of a picture in a buffer of the card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plane {
    /// Bytes from the start of the buffer.
    pub start: u32,
    /// Bytes from one row to the next.
    pub row: u32,
}

/// How a picture lies in a buffer of the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// How its points are kept: [`Points::Nv12`] or [`Points::P010`].
    pub points: Points,
    /// Points from left to right.
    pub width: u32,
    /// Points from top to bottom.
    pub height: u32,
    /// The order in which the card keeps the points, a number that only drivers know
    /// (`DRM_FORMAT_MOD_*`). 0 stands for one row after the other.
    pub order: u64,
    /// How many of the planes there are: light, colour, and up to two with what the card
    /// has packed.
    pub count: u8,
    /// The planes. One that is not there is empty.
    pub planes: [Plane; PLANES],
    /// What the colours mean, as in [`super::words::Picture::colours`].
    pub colours: [u8; 4],
}

impl Card {
    /// How the points are named among graphics drivers (`DRM_FORMAT_*`).
    ///
    /// Nothing for a form that no decoder on a card makes.
    #[must_use]
    pub const fn fourcc(&self) -> Option<u32> {
        match self.points {
            Points::Nv12 => Some(u32::from_le_bytes(*b"NV12")),
            Points::P010 => Some(u32::from_le_bytes(*b"P010")),
            Points::I420 | Points::Bgra => None,
        }
    }

    /// Whether this can be a picture in a buffer of `size` bytes.
    ///
    /// Light and colour must lie inside the buffer. Where the rest lies is known to the
    /// driver only, which checks it when the buffer is drawn.
    #[must_use]
    pub fn fits(&self, size: u64) -> bool {
        let sizes = 1..=LARGEST;
        let most = if self.order == 0 { 2 } else { PLANES as u8 };
        self.fourcc().is_some()
            && sizes.contains(&self.width)
            && sizes.contains(&self.height)
            && (2..=most).contains(&self.count)
            && known(self.colours)
            && self.light_and_colour_fit(size)
            && self.packed_fits(size)
    }

    fn light_and_colour_fit(&self, size: u64) -> bool {
        let least = self.points.least(self.width).unwrap_or(u32::MAX);
        let rows = [self.height, self.height.div_ceil(2)];
        self.planes.iter().zip(rows).all(|(plane, rows)| {
            let end = u64::from(plane.start) + u64::from(plane.row) * u64::from(rows);
            (least..=4 * LARGEST).contains(&plane.row) && end <= size
        })
    }

    /// The other planes begin inside the buffer, and those that are not there are empty.
    fn packed_fits(&self, size: u64) -> bool {
        let (there, empty) = self.planes.split_at(usize::from(self.count));
        let inside = |plane: &Plane| u64::from(plane.start) < size && plane.row <= 4 * LARGEST;
        there.iter().skip(2).all(inside) && empty.iter().all(|plane| *plane == Plane::default())
    }

    /// Put it into bytes, for the buffer with this number.
    #[must_use]
    pub fn write(&self, place: u8) -> [u8; CARD] {
        let mut out = [0; CARD];
        (out[0], out[1], out[2]) = (place, self.points as u8, self.count);
        out[4..8].copy_from_slice(&self.colours);
        out[8..12].copy_from_slice(&self.width.to_le_bytes());
        out[12..16].copy_from_slice(&self.height.to_le_bytes());
        out[16..24].copy_from_slice(&self.order.to_le_bytes());
        for (at, plane) in (24..).step_by(8).zip(self.planes) {
            out[at..at + 4].copy_from_slice(&plane.start.to_le_bytes());
            out[at + 4..at + 8].copy_from_slice(&plane.row.to_le_bytes());
        }
        out
    }

    /// Read it from bytes that may be anything, together with a buffer of `size` bytes that
    /// must have the number `place`.
    ///
    /// # Errors
    ///
    /// When it is for another number, or when no such picture can be in the buffer.
    pub fn read(bytes: &[u8; CARD], place: u8, size: u64) -> Result<Self, Wrong> {
        let points = [Points::Nv12, Points::P010];
        let card = Self {
            points: *points.get(usize::from(bytes[1])).ok_or(Wrong::Word)?,
            width: short(bytes, 8),
            height: short(bytes, 12),
            order: long(bytes, 16),
            count: bytes[2],
            planes: std::array::from_fn(|at| Plane {
                start: short(bytes, 24 + 8 * at),
                row: short(bytes, 28 + 8 * at),
            }),
            colours: [bytes[4], bytes[5], bytes[6], bytes[7]],
        };
        if card.write(place) != *bytes {
            return Err(Wrong::Word);
        }
        if card.fits(size) { Ok(card) } else { Err(Wrong::Shape) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What an AMD card gives for a film of 1920 x 1080: 1088 rows of light, then 544 of colour.
    const FILM: Card = Card {
        points: Points::Nv12,
        width: 1920,
        height: 1080,
        order: 0x0200_0000_0000_0901,
        count: 2,
        planes: [
            Plane { start: 0, row: 2048 },
            Plane {
                start: 2_228_224,
                row: 2048,
            },
            Plane { start: 0, row: 0 },
            Plane { start: 0, row: 0 },
        ],
        colours: [1, 1, 1, 0],
    };
    const SIZE: u64 = 2_228_224 + 2048 * 540;

    #[test]
    fn a_card_that_is_written_is_read_again() {
        let mut packed = FILM;
        (packed.points, packed.width, packed.count) = (Points::P010, 1000, 4);
        packed.planes[2] = Plane { start: 9, row: 64 };
        packed.planes[3] = Plane {
            start: SIZE as u32 - 1,
            row: 0,
        };
        for card in [FILM, packed] {
            assert_eq!(Card::read(&card.write(31), 31, SIZE), Ok(card));
            assert_eq!(Card::read(&card.write(31), 30, SIZE), Err(Wrong::Word));
        }
        let names = [Points::Nv12, Points::P010, Points::I420, Points::Bgra];
        let names = names.map(|points| Card { points, ..FILM }.fourcc());
        assert_eq!(names, [Some(0x3231_564e), Some(0x3031_3050), None, None]);
    }

    /// Each change alone makes the film impossible.
    fn refused(changes: &[fn(&mut Card)]) {
        for (at, change) in changes.iter().enumerate() {
            let mut card = FILM;
            change(&mut card);
            assert!(!card.fits(SIZE), "change {at}");
            assert!(Card::read(&card.write(0), 0, SIZE).is_err(), "change {at}");
        }
    }

    #[test]
    fn a_picture_that_leaves_its_buffer_is_refused() {
        assert!(FILM.fits(SIZE) && !FILM.fits(SIZE - 1) && !FILM.fits(0));
        refused(&[
            |card| card.width = 2049,
            |card| card.points = Points::P010,
            |card| card.planes[0].start = SIZE as u32,
            |card| card.planes[1].start += 1,
            |card| card.planes[1].start = u32::MAX,
            |card| card.planes[1].row = 1919,
            |card| card.planes[0].row = u32::MAX,
        ]);
    }

    #[test]
    fn a_picture_that_cannot_be_on_a_card_is_refused() {
        refused(&[
            |card| card.points = Points::Bgra,
            |card| card.width = 0,
            |card| card.width = LARGEST + 1,
            |card| card.width = u32::MAX,
            |card| card.height = 0,
            |card| card.height = LARGEST + 1,
            |card| card.colours[0] = 77,
        ]);
        let mut unused = FILM.write(0);
        unused[3] = 1;
        assert_eq!(Card::read(&unused, 0, SIZE), Err(Wrong::Word));
    }

    #[test]
    fn a_packed_part_must_begin_inside_the_buffer() {
        fn third(card: &mut Card, start: u32, row: u32) {
            (card.count, card.planes[2]) = (3, Plane { start, row });
        }
        let mut right = FILM;
        third(&mut right, SIZE as u32 - 1, 4 * LARGEST);
        assert!(right.fits(SIZE));
        refused(&[
            |card| third(card, SIZE as u32, 1),
            |card| third(card, 1, 4 * LARGEST + 1),
            |card| card.planes[2].start = 1, // it is not among the two that are there
            |card| card.count = 1,
            |card| card.count = 5,
            |card| (card.order, card.count) = (0, 3), // nothing is packed in this order
        ]);
    }
}
