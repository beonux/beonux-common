// SPDX-License-Identifier: MIT OR Apache-2.0
//! Buffers of the graphics card do not go from one process to the other on a Mac: there they are no open files. Nothing
//! is sent, so pictures go through the memory.

use std::io::{Error, ErrorKind, Result};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// No record goes with a buffer.
///
/// # Errors
///
/// Always.
pub(super) fn send(_: &UnixStream, _: &[u8], _: BorrowedFd<'_>) -> Result<()> {
    Err(Error::from(ErrorKind::Unsupported))
}

/// No record comes with a buffer. A locked process that says so has broken a rule.
///
/// # Errors
///
/// Always.
pub(super) fn received<const N: usize>(_: &UnixStream) -> Result<([u8; N], OwnedFd)> {
    Err(Error::from(ErrorKind::InvalidData))
}

/// No file is such a buffer.
///
/// # Errors
///
/// Always.
pub(super) fn size(_: &OwnedFd) -> Result<u64> {
    Err(Error::from(ErrorKind::InvalidData))
}

/// There is no card to wait for.
pub(super) fn ready(_: BorrowedFd<'_>, _: Duration) -> bool {
    false
}
