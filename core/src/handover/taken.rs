// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one decision that puts a place into the hands of the window. It needs nothing
//! else, so that Anneal can read this file by itself.

/// Whether the window takes a piece. `fits`: its numbers make sense and it is not larger
/// than its place. `there`: the locked process may fill that place. `now`: it belongs to
/// the current turn. `ended`: this turn is over. `forward`: it is not due before the last
/// one of its kind.
pub(crate) const fn taken(fits: bool, there: bool, now: bool, ended: bool, forward: bool) -> bool {
    fits & there & (!now | (!ended & forward))
}
