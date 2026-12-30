// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever bytes come, the reader stays inside them, and what was written comes back.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_common::fields::{Reader, Writer};
use libfuzzer_sys::fuzz_target;

/// Reads fields as `kinds` says, writes them again and gets the same bytes.
fn read_again(kinds: &[u8], bytes: &[u8]) {
    let (mut reader, mut writer) = (Reader::new(bytes), Writer::default());
    for &kind in kinds {
        let most = u32::from(kind);
        let field = if kind % 2 == 0 {
            reader.number().map(|number| writer.add_number(number))
        } else {
            reader.text(most).map(|text| writer.add_text(text, most))
        };
        if field.is_none() {
            break;
        }
    }
    let again = writer.bytes();
    assert_eq!(again, bytes[..again.len()]);
}

/// The start of a text comes back, and it is as long as it may be.
fn cut(text: &str, most: u32) {
    let mut writer = Writer::default();
    writer.add_text(text, most);
    let bytes = writer.bytes();
    let start = Reader::new(&bytes).text(most).expect("it was just written");
    assert!(text.starts_with(start));
    let next = text[start.len()..].chars().next();
    assert!(next.is_none_or(|next| start.len() + next.len_utf8() > most as usize));
}

fuzz_target!(|bytes: &[u8]| {
    let Some((head, rest)) = bytes.split_first_chunk::<8>() else {
        return;
    };
    read_again(head, rest);
    cut(&String::from_utf8_lossy(rest), head[0].into());
});
