// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever bytes come, a word or an order is refused or has exactly this one form, and
//! what it describes can be.
#![no_main]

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

fuzz_target!(|bytes: &[u8]| {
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
