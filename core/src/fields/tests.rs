// SPDX-License-Identifier: MIT OR Apache-2.0
//! What was written comes back, and wrong bytes give nothing.

use super::*;

fn written(text: &str, most: u32) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.add_text(text, most);
    writer.bytes()
}

#[test]
fn numbers_and_texts_come_back_in_their_order() {
    let mut writer = Writer::default();
    writer.add_number(u64::MAX);
    writer.add_text("Français", 9);
    writer.add_text("", 0);
    writer.add_number(7);
    let bytes = writer.clone().bytes();
    assert_eq!(bytes.len(), 8 + 4 + 9 + 4 + 8);
    let mut reader = Reader::new(&bytes);
    assert_eq!(reader.number(), Some(u64::MAX));
    assert_eq!(reader.text(9), Some("Français"));
    assert_eq!(reader.text(0), Some(""));
    assert!(!reader.is_over());
    assert_eq!(reader.number(), Some(7));
    assert!(reader.is_over());
    assert_eq!((reader.number(), reader.text(9)), (None, None));
}

#[test]
fn a_long_text_ends_with_a_whole_letter() {
    for (most, cut) in [
        (0, ""),
        (1, "a"),
        (2, "a"),
        (3, "aé"),
        (4, "aé"),
        (5, "aé"),
        (6, "aé中"),
        (7, "aé中"),
    ] {
        assert_eq!(Reader::new(&written("aé中", most)).text(8), Some(cut), "{most}");
    }
}

#[test]
fn a_text_that_is_longer_than_allowed_is_not_read() {
    let bytes = written("four", 4);
    assert_eq!(Reader::new(&bytes).text(3), None);
    assert_eq!(Reader::new(&bytes).text(4), Some("four"));
}

#[test]
fn bytes_that_end_too_early_give_nothing() {
    let bytes = written("four", 4);
    for end in 0..bytes.len() {
        assert_eq!(Reader::new(&bytes[..end]).text(4), None, "{end}");
        assert_eq!(Reader::new(&bytes[..end]).number(), None, "{end}");
    }
    assert_eq!(Reader::new(&[255; 9]).text(u32::MAX), None);
}

#[test]
fn bytes_that_are_no_letters_give_no_text() {
    let mut bytes = written("four", 4);
    bytes[7] = 0xFF;
    assert_eq!(Reader::new(&bytes).text(4), None);
}

#[test]
fn a_text_in_front_of_four_gigabytes_is_read() {
    // Linux gives memory of zeros only where it is touched, so this takes a few KB.
    let mut bytes = vec![0; 1 << 32 | HEAD];
    (bytes[0], bytes[HEAD]) = (1, b'a');
    assert_eq!(Reader::new(&bytes).text(1), Some("a"));
}
