// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever bytes come, a word or an order is refused or has exactly this one form, and
//! what it describes can be.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_common::handover::card::{CARD, Card};
use beonux_common::handover::words::{LARGEST, Order, Piece, Word};
use libfuzzer_sys::fuzz_target;

/// The largest piece: three halves of the longest rows of the highest picture.
const MOST: usize = 6 * (LARGEST as usize) * (LARGEST as usize);

fn check(piece: Piece) {
    let bytes = piece.bytes().expect("a word has only pieces that can be");
    assert!((1..=MOST).contains(&bytes));
    let Piece::Picture(picture) = piece else { return };
    let mut end = 0;
    for part in picture.parts().expect("the picture was accepted") {
        assert_eq!(part.start, end, "each part follows the one before");
        end += part.row * part.rows;
    }
    assert_eq!(end, bytes);
}

/// Light and colour of an accepted picture lie inside the buffer, whatever the numbers are.
fn check_card(bytes: &[u8; CARD], size: u64) {
    let Ok(card) = Card::read(bytes, bytes[0], size) else {
        return;
    };
    assert_eq!(card.write(bytes[0]), *bytes);
    for (plane, rows) in card.planes.iter().zip([card.height, card.height.div_ceil(2)]) {
        assert!(plane.row >= card.width);
        assert!(u64::from(plane.start) + u64::from(plane.row) * u64::from(rows) <= size);
    }
}

/// A card that is close to a right one, so that the last rules are reached as well.
fn close(mut bytes: [u8; CARD]) -> [u8; CARD] {
    (bytes[1], bytes[2], bytes[3]) = (bytes[1] & 1, 2 + (bytes[2] & 3), 0);
    bytes[4..8].copy_from_slice(&[1, 1, 1, 0]);
    for high in [10, 11, 14, 15, 27, 30, 31, 35, 38, 39, 43, 46, 47, 51, 54, 55] {
        bytes[high] = 0;
    }
    if bytes[2] == 2 {
        bytes[40..].fill(0);
    }
    bytes
}

fuzz_target!(|bytes: &[u8]| {
    if let (Some(record), Some(size)) = (bytes.first_chunk(), bytes.last_chunk()) {
        let size = u64::from_le_bytes(*size);
        check_card(record, size);
        check_card(&close(*record), size >> 32);
    }
    if let Some(Ok((word, turn))) = bytes.first_chunk().map(Word::read) {
        assert_eq!(word.write(turn), bytes[..32]);
        if let Word::Piece { piece, .. } = word {
            check(piece);
        }
    }
    if let Some(Ok(order)) = bytes.first_chunk().map(Order::read) {
        assert_eq!(order.write(), bytes[..16]);
    }
});
