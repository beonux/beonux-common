// SPDX-License-Identifier: MIT OR Apache-2.0
//! Make sure that this process is locked in before it reads a file of a stranger.
//!
//! On Linux a process closes itself in. On a Mac the system does it at the start of a program that is signed with the
//! App Sandbox and nothing beside it: no network, no file of the person, only what the window hands over as an open
//! file. [`lock`] tries what must be closed, and gives an error when it is open. So a program with a wrong signature
//! reads nothing. Then it gives up two more rights, which the App Sandbox leaves: to start a program, and to write
//! into any file, also in the folder that the system gave it.
// Calls to the system that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

use std::ffi::c_int;
use std::fs::{File, remove_file};
use std::io::{Error, ErrorKind, Result};
use std::net::UdpSocket;
use std::os::fd::RawFd;
use std::path::{Path, PathBuf};

/// How long a file may get, and how many programs this user may run.
const FILE_SIZE: c_int = 1;
const PROGRAMS: c_int = 7;

/// The signal for a file that gets too long, and the way to leave a signal alone.
const TOO_LONG: c_int = 25;
const IGNORE: usize = 1;

/// What a locked process may still open. On a Mac the signature of the program says it, and not these rules. They are
/// here so that the same program can be built for both systems.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rules<'a> {
    /// Open files that stay open. [`crate::handover::hand`] gives no other to the program.
    pub keep: &'a [RawFd],
    /// Folders and files to read. The App Sandbox opens the parts of the system and those of the app.
    pub read: &'a [&'a Path],
    /// Devices. The App Sandbox opens none.
    pub devices: &'a [&'a Path],
}

unsafe extern "C" {
    fn setrlimit(what: c_int, limits: *const [u64; 2]) -> c_int;
    fn signal(which: c_int, how: usize) -> usize;
}

/// Make sure that this process is locked in, and give up what is left.
///
/// # Errors
///
/// When the network or a folder outside is open, so the program was not signed with the App Sandbox, or when macOS does
/// not take a right away. The process must then end and read nothing.
pub fn lock(_: &Rules) -> Result<()> {
    network_is_closed()?;
    folders_are_closed()?;
    give_up(PROGRAMS)?;
    // A library that tries to write a file gets an error, and does without it. The signal would end the process.
    // SAFETY: only numbers are passed, and no function of ours is called by a signal.
    unsafe { signal(TOO_LONG, IGNORE) };
    give_up(FILE_SIZE)
}

fn closed<T>(tried: Result<T>, what: &str) -> Result<()> {
    match tried {
        Err(error) if error.kind() == ErrorKind::PermissionDenied => Ok(()),
        Err(error) => Err(Error::other(format!("{what}: {error}"))),
        Ok(_) => Err(Error::other(format!("{what} is open: the App Sandbox is missing"))),
    }
}

fn network_is_closed() -> Result<()> {
    closed(UdpSocket::bind("127.0.0.1:0"), "the network")
}

/// Everybody may make a file in this folder, but no program in the App Sandbox.
fn folders_are_closed() -> Result<()> {
    let place = PathBuf::from(format!("/private/tmp/beonux-lock-{}", std::process::id()));
    let made = File::create_new(&place);
    if made.is_ok() {
        // It is ours, as it was not there before.
        remove_file(&place)?;
    }
    closed(made, "a folder outside")
}

/// Set a limit to nothing. It never goes up again.
fn give_up(what: c_int) -> Result<()> {
    // SAFETY: the system only reads the two numbers, and they live through the call.
    match unsafe { setrlimit(what, &[0, 0]) } {
        0 => Ok(()),
        _ => Err(Error::last_os_error()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_free_process_is_refused() {
        let said = lock(&Rules::default()).unwrap_err().to_string();
        assert!(said.contains("the App Sandbox is missing"), "{said}");
        assert!(folders_are_closed().is_err());
        assert!(closed::<()>(Err(Error::from(ErrorKind::NotFound)), "a folder").is_err());
        assert!(closed::<()>(Err(Error::from(ErrorKind::PermissionDenied)), "a folder").is_ok());
        assert!(give_up(-1).is_err());
    }
}
