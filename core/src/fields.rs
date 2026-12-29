// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numbers and texts, one after another in bytes.
//!
//! The hand-over carries bytes whose meaning the app knows, such as the list of sounds of a
//! film. [`Writer`] puts such a list together. [`Reader`] takes it apart again, and what it
//! reads may come from a stranger: it gives a number or a text that lies inside the bytes,
//! or nothing.

mod holds;

use holds::holds;

/// Bytes in front of a text: its length.
const HEAD: usize = 4;

/// Puts numbers and texts one after another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    /// One more number.
    pub fn add_number(&mut self, number: u64) {
        self.bytes.extend(number.to_le_bytes());
    }

    /// One more text. Of a longer one than `most` bytes comes the start, up to a whole letter.
    pub fn add_text(&mut self, text: &str, most: u32) {
        let mut length = text.len().min(most as usize);
        while !text.is_char_boundary(length) {
            length -= 1;
        }
        self.bytes.extend((length as u32).to_le_bytes());
        self.bytes.extend(&text.as_bytes()[..length]);
    }

    /// All of it.
    #[must_use]
    pub fn bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// Reads what a [`Writer`] wrote, in the same order.
#[derive(Clone, Debug)]
pub struct Reader<'bytes> {
    left: &'bytes [u8],
}

impl<'bytes> Reader<'bytes> {
    /// Reads these bytes from their start.
    #[must_use]
    pub fn new(bytes: &'bytes [u8]) -> Self {
        Self { left: bytes }
    }

    /// The next number. Nothing when too few bytes are left.
    pub fn number(&mut self) -> Option<u64> {
        let (number, left) = self.left.split_first_chunk()?;
        self.left = left;
        Some(u64::from_le_bytes(*number))
    }

    /// The next text. Nothing when it is longer than `most` bytes or than what is left, or
    /// when it is no text.
    pub fn text(&mut self, most: u32) -> Option<&'bytes str> {
        let (length, left) = self.left.split_first_chunk::<HEAD>()?;
        let length = u32::from_le_bytes(*length);
        let there = u32::try_from(left.len()).unwrap_or(u32::MAX);
        if !holds(there, length, most) {
            return None;
        }
        let (text, left) = left.split_at(length as usize);
        self.left = left;
        std::str::from_utf8(text).ok()
    }

    /// Whether all bytes were read.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.left.is_empty()
    }
}

#[cfg(test)]
mod tests;
