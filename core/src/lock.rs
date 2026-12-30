// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lock this process in before it reads a file of a stranger.
//!
//! A window opens a film, a song or a PDF, and hands it over as an open file. The process
//! that reads it calls [`lock`] first. From then on it can use what it already holds, read
//! the folders that were named, and nothing else. There is no way back.
// Calls to the kernel that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

use std::ffi::{c_int, c_long, c_ulong};
use std::fs::{File, OpenOptions};
use std::io::{Error, Result};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use crate::filter::{self, Machine, Step};

#[cfg(target_arch = "x86_64")]
const HERE: (&Machine, c_long) = (&filter::X86_64, 317);
#[cfg(target_arch = "aarch64")]
const HERE: (&Machine, c_long) = (&filter::AARCH64, 277);

const CREATE_RULESET: c_long = 444;
const ADD_RULE: c_long = 445;
const RESTRICT_SELF: c_long = 446;
const CLOSE_RANGE: c_long = 436;

const O_PATH: c_int = 0o10_000_000;
const NO_NEW_PRIVILEGES: c_int = 38;

// What Landlock can hold back in files, by its number.
const WRITE: u64 = 1 << 1;
const READ: u64 = 1 << 2;
const LIST: u64 = 1 << 3;
const DEVICE_ORDERS: u64 = 1 << 15;

/// The oldest Landlock that also stops a file from being cut (Linux 6.2).
const OLDEST: c_long = 3;

/// What a locked process may still open.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rules<'a> {
    /// Open files that stay open, beside the three standard ones. All others are closed.
    pub keep: &'a [RawFd],
    /// Folders and files to read. One that is not there is left out.
    pub read: &'a [&'a Path],
    /// Devices to read, write and give orders to, such as the graphics chip. Of that one name
    /// only the part that draws (`renderD*`), as `card*` also sets the screen.
    pub devices: &'a [&'a Path],
}

#[repr(C)]
struct Handled {
    files: u64,
    network: u64,
    scope: u64,
}

#[repr(C, packed)]
struct Beneath {
    allowed: u64,
    parent: c_int,
}

#[repr(C)]
struct Program {
    length: u16,
    steps: *const Step,
}

unsafe extern "C" {
    fn syscall(number: c_long, ...) -> c_long;
    fn prctl(option: c_int, ...) -> c_int;
}

fn checked(answer: c_long) -> Result<c_long> {
    if answer < 0 {
        Err(Error::last_os_error())
    } else {
        Ok(answer)
    }
}

/// Lock this process in.
///
/// # Errors
///
/// When Linux cannot do it, or when the process already has a second thread, as that one
/// would stay free. The process may then be locked in half, so it must end and read nothing.
pub fn lock(rules: &Rules) -> Result<()> {
    if std::fs::read_dir("/proc/self/task")?.count() != 1 {
        return Err(Error::other("a second thread is running, and would stay free"));
    }
    close_others(rules.keep)
        .and_then(|()| refuse_new_rights())
        .and_then(|()| close_files(rules))
        .and_then(|()| close_calls())
}

/// No program that this one starts can have more rights than it has itself.
fn refuse_new_rights() -> Result<()> {
    let (on, none): (c_ulong, c_ulong) = (1, 0);
    // SAFETY: this order takes four numbers and touches no memory of ours.
    let answer = unsafe { prctl(NO_NEW_PRIVILEGES, on, none, none, none) };
    checked(answer.into()).map(drop)
}

/// Close every open file that is not named, so that none is left over from the window.
fn close_others(keep: &[RawFd]) -> Result<()> {
    let mut keep: Vec<u32> = keep.iter().filter_map(|&file| u32::try_from(file).ok()).collect();
    keep.sort_unstable();
    let mut from = 3;
    let mut kept = keep.into_iter().filter(|&file| file >= 3).chain([u32::MAX]);
    kept.try_for_each(|file| {
        let first = std::mem::replace(&mut from, file.saturating_add(1));
        if first >= file {
            return Ok(());
        }
        // SAFETY: only numbers are passed. Nothing else in this process uses the files:
        // it has one thread, and the caller named those that it holds.
        checked(unsafe { syscall(CLOSE_RANGE, first, file - 1, 0 as c_int) }).map(drop)
    })
}

/// What the Landlock of this kernel can hold back, and how much of `Handled` it knows.
fn handled(version: c_long) -> Result<(Handled, usize)> {
    if version < OLDEST {
        return Err(Error::other("this Linux has no Landlock, or one that is too old"));
    }
    let files = if version >= 5 { (1 << 16) - 1 } else { (1 << 15) - 1 };
    let size = match version {
        ..4 => 8,
        4 | 5 => 16,
        _ => 24,
    };
    Ok((
        Handled {
            files,
            network: 3,
            scope: 3,
        },
        size,
    ))
}

fn close_files(rules: &Rules) -> Result<()> {
    // SAFETY: with no address and the flag 1 the kernel only answers with its version.
    let version = unsafe { syscall(CREATE_RULESET, std::ptr::null::<Handled>(), 0_usize, 1 as c_int) };
    handled(version).and_then(|(all, size)| new_set(&all, size).and_then(|set| close_all_but(rules, &set, &all)))
}

/// An empty set of rules for all that is named.
fn new_set(all: &Handled, size: usize) -> Result<File> {
    // SAFETY: `all` lives through the call, and `size` is never more than its size.
    let number = checked(unsafe { syscall(CREATE_RULESET, &raw const *all, size, 0 as c_int) });
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    number.map(|number| unsafe { File::from_raw_fd(number as RawFd) })
}

fn close_all_but(rules: &Rules, set: &File, all: &Handled) -> Result<()> {
    for path in rules.read {
        allow(set, path, READ | LIST)?;
    }
    for path in rules.devices {
        allow(set, path, (READ | WRITE | LIST | DEVICE_ORDERS) & all.files)?;
    }
    // SAFETY: only numbers are passed, and `set` is open.
    checked(unsafe { syscall(RESTRICT_SELF, set.as_raw_fd(), 0 as c_int) }).map(drop)
}

fn allow(set: &File, path: &Path, wanted: u64) -> Result<()> {
    let place = match OpenOptions::new().read(true).custom_flags(O_PATH).open(path) {
        Ok(place) => place,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let allowed = if place.metadata().is_ok_and(|about| about.is_dir()) {
        wanted
    } else {
        wanted & !LIST
    };
    let rule = Beneath {
        allowed,
        parent: place.as_raw_fd(),
    };
    // SAFETY: `rule` has the form of the kernel for kind 1, and it and both files live
    // through the call.
    checked(unsafe { syscall(ADD_RULE, set.as_raw_fd(), 1 as c_int, &raw const rule, 0 as c_int) }).map(drop)
}

fn close_calls() -> Result<()> {
    let (machine, seccomp) = HERE;
    let steps = filter::program(machine, std::process::id());
    let program = Program {
        length: steps.len() as u16,
        steps: steps.as_ptr(),
    };
    // SAFETY: `program` names `steps` with its length, both live through the call, and the
    // kernel makes its own copy.
    checked(unsafe { syscall(seccomp, 1 as c_int, 0 as c_int, &raw const program) }).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The general list has the numbers of Arm. Intel has a list of its own, in one of two folders.
    #[cfg(target_arch = "x86_64")]
    const HEADERS: &[&str] = &[
        "/usr/include/asm/unistd_64.h",
        "/usr/include/x86_64-linux-gnu/asm/unistd_64.h",
    ];
    #[cfg(target_arch = "aarch64")]
    const HEADERS: &[&str] = &["/usr/include/asm-generic/unistd.h"];

    #[test]
    fn what_linux_refuses_is_an_error() {
        let no_set = File::open("/dev/null").unwrap();
        // A folder that cannot be, and then a set of rules that is none.
        assert!(allow(&no_set, Path::new("/dev/null/x"), READ).is_err());
        assert!(allow(&no_set, Path::new("/"), READ).is_err());
        assert!(allow(&no_set, Path::new("/is/not/there"), READ).is_ok());
    }

    #[test]
    fn an_old_linux_is_refused_and_a_newer_one_gets_all_it_knows() {
        assert!(handled(-1).is_err() && handled(2).is_err());
        let known = |version| handled(version).map(|(all, size)| (all.files, size)).unwrap();
        assert_eq!(known(3), (0x7fff, 8));
        assert_eq!(known(4), (0x7fff, 16));
        assert_eq!(known(5), (0xffff, 16));
        assert_eq!(known(7), (0xffff, 24));
    }

    #[test]
    fn the_numbers_are_those_of_this_linux() {
        let text: String = HEADERS
            .iter()
            .filter_map(|place| std::fs::read_to_string(place).ok())
            .collect();
        assert!(!text.is_empty(), "the kernel headers are needed for this test");
        let known = |name: &str| {
            text.lines().find_map(|line| {
                let mut words = line.split_whitespace();
                let mut right = words.next() == Some("#define");
                // On Arm a few old names have the number of bits in them: `__NR3264_fcntl`.
                let said = words.next().and_then(|word| word.strip_prefix("__NR"));
                right &= said.map(|word| word.trim_start_matches("3264")) == Some(&format!("_{name}"));
                right
                    .then(|| words.next().and_then(|word| word.parse::<u32>().ok()))
                    .flatten()
            })
        };
        let (machine, seccomp) = HERE;
        for &(name, number) in machine.refused.iter().chain(machine.of_itself) {
            assert_eq!(known(name), Some(number), "{name}");
        }
        assert_eq!(known("clone"), Some(machine.clone));
        assert_eq!(known("clone3"), Some(filter::CLONE3));
        assert_eq!(known("socketpair"), Some(machine.socketpair));
        assert_eq!(known("tgkill"), Some(machine.tgkill));
        assert_eq!(known("fcntl"), Some(machine.fcntl));
        assert_eq!(known("ioctl"), Some(machine.ioctl));
        // The last call that somebody has looked at; older headers do not have it yet.
        assert_eq!(known("mseal").unwrap_or(filter::NEWER - 1) + 1, filter::NEWER);
        assert_eq!(known("seccomp").map(c_long::from), Some(seccomp));
        assert_eq!(known("close_range").map(c_long::from), Some(CLOSE_RANGE));
        assert_eq!(known("landlock_create_ruleset").map(c_long::from), Some(CREATE_RULESET));
    }
}
