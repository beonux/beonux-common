// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the windows of the Beonux apps share, for GTK 4.16 or later.
//!
//! [`style::install`] gives every window with the class `beonux` our colours and type, and
//! follows the desktop between light and dark. [`button`] makes the round buttons,
//! and [`menu`] the menu of an app.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod button;
pub mod colours;
pub mod menu;
pub mod style;
