// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pictures and sound from a locked process to its window.
//!
//! The window makes a [`Handover`] before the other process starts: a memory with a few
//! places, and two pairs of sockets. The locked process writes a piece into a free place
//! and sends its numbers. The window checks them, shows or plays the piece and gives the
//! place back. A slow window makes the locked process wait.
//!
//! The window trusts nothing. Every number is checked by [`desk`] before the memory is
//! touched, and no number is ever read from the memory. The locked process can change a
//! piece while the window reads it. That gives a wrong picture and nothing more.

pub mod card;
pub mod desk;
mod taken;
pub mod words;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod memory;
#[cfg(target_os = "linux")]
mod passing;
#[cfg(target_os = "macos")]
#[path = "handover/passing/mac.rs"]
mod passing;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod reader;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod window;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use memory::{hand, received};
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use reader::{Cards, Orders, Reader, Room, Shown};
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use window::{Event, Handover, Held, HeldCard, Remote, Window};
