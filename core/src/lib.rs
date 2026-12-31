// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the Beonux apps share and what needs no window.
//!
//! [`lock`] closes a process in before it reads the file of a stranger, [`handover`] brings what it made to the
//! window, and [`fields`] packs numbers and texts:
//!
//! ```rust
//! use beonux_common::fields::{Reader, Writer};
//!
//! let mut writer = Writer::default();
//! writer.add_number(2);
//! writer.add_text("Commentary", 200); // at most 200 bytes, up to a whole letter
//! let bytes = writer.bytes();
//!
//! let mut reader = Reader::new(&bytes);
//! assert_eq!(reader.number(), Some(2));
//! assert_eq!(reader.text(200), Some("Commentary"));
//! assert!(reader.is_over());
//! ```
//!
//! The example `first_line` uses all three.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod fields;
pub mod filter;
pub mod handover;
#[cfg(target_os = "linux")]
pub mod lock;
#[cfg(target_os = "macos")]
#[path = "lock/mac.rs"]
pub mod lock;
