// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the Beonux apps share and what needs no window.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod fields;
pub mod filter;
pub mod handover;
#[cfg(target_os = "linux")]
pub mod lock;
