// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the windows of the Beonux apps share, for GTK 4.16 or later.
//!
//! [`style::install`] gives every window with the class `beonux` our colours and type, and
//! follows the desktop between light and dark. The other modules make the controls, each one
//! in one way for all apps: [`button`], [`field`], [`choice`], [`row`], [`way`] and [`menu`].
//! `docs/CONTROLS.md` says which one is for what.
//!
//! The licence of this crate does not cover the Beonux symbol, the "b" that [`button::logo`] draws
//! from `src/logo.path`. It is a mark: copyright Sebastien Rousseau, all rights reserved. An app
//! that is not a part of Beonux shows a symbol of its own on its menu button.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod button;
pub mod choice;
pub mod colours;
pub mod field;
pub mod menu;
pub mod row;
pub mod style;
pub mod way;
