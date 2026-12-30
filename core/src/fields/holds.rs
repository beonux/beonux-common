// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one decision about the length of a text. It needs nothing else, so that Anneal can
//! read this file by itself.

/// Whether a text of `length` bytes is read. `left`: so many bytes are there. `most`: the
/// app takes no longer text.
pub(crate) const fn holds(left: u32, length: u32, most: u32) -> bool {
    (length <= left) & (length <= most)
}
