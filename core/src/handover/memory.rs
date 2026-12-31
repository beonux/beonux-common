// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shared memory, and open files for another process.
// Calls to the kernel that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

#[cfg(target_os = "macos")]
use std::ffi::CString;
use std::ffi::{c_char, c_int, c_long, c_uint, c_void};
use std::fs::File;
use std::io::{Error, Result};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "linux")]
const CLOSE_ON_START: c_uint = 1;
#[cfg(target_os = "linux")]
const ALLOW_SEALING: c_uint = 2;

const SET_FLAGS: c_int = 2;
const CLOSED_ON_START: c_int = 1;
#[cfg(target_os = "linux")]
const ADD_SEALS: c_int = 1033;
/// Not shorter, not longer, and no seal can be added or taken away.
#[cfg(target_os = "linux")]
const FIXED: c_int = 0b111;
/// To read and write, made now, and an error when there is one already.
#[cfg(target_os = "macos")]
const NEW: c_int = 0x0002 | 0x0200 | 0x0800;

const READ: c_int = 1;
const WRITE: c_int = 2;
const SHARED: c_int = 1;

/// Where the new program finds the numbers of its open files.
const NAME: &str = "BEONUX_OPEN_FILES";

unsafe extern "C" {
    #[cfg(target_os = "linux")]
    fn memfd_create(name: *const c_char, flags: c_uint) -> c_int;
    #[cfg(target_os = "macos")]
    fn shm_open(name: *const c_char, how: c_int, ...) -> c_int;
    #[cfg(target_os = "macos")]
    fn shm_unlink(name: *const c_char) -> c_int;
    #[cfg(target_os = "macos")]
    fn getdtablesize() -> c_int;
    fn fcntl(file: c_int, order: c_int, ...) -> c_int;
    fn mmap(at: *mut c_void, bytes: usize, may: c_int, flags: c_int, file: c_int, start: c_long) -> *mut c_void;
    fn munmap(at: *mut c_void, bytes: usize) -> c_int;
}

fn checked(answer: c_int) -> Result<c_int> {
    if answer < 0 {
        Err(Error::last_os_error())
    } else {
        Ok(answer)
    }
}

/// Memory of a fixed size that another process can map as well. macOS lets such a memory get its size once and never
/// again, and rounds it up to whole pages.
#[cfg(target_os = "macos")]
pub(super) fn sealed(bytes: usize) -> Result<OwnedFd> {
    let file = nameless()?;
    file.set_len(bytes as u64)?;
    Ok(file.into())
}

/// A new memory that has lost its name again, so no other program can find it.
#[cfg(target_os = "macos")]
fn nameless() -> Result<File> {
    static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let name = format!(
        "/beonux-{}-{}",
        std::process::id(),
        MADE.fetch_add(1, Ordering::Relaxed)
    );
    let name = CString::new(name)?;
    // SAFETY: the name ends with a zero and lives through the call. Only this user may open it.
    let number = checked(unsafe { shm_open(name.as_ptr(), NEW, 0o600 as c_uint) })?;
    // SAFETY: the system has just made this open file, and nobody else has it.
    let file = unsafe { File::from_raw_fd(number) };
    // SAFETY: as above.
    checked(unsafe { shm_unlink(name.as_ptr()) })?;
    // SAFETY: only numbers are passed, and the file is open.
    checked(unsafe { fcntl(number, SET_FLAGS, CLOSED_ON_START) })?;
    Ok(file)
}

/// Memory of a fixed size that another process can map as well.
#[cfg(target_os = "linux")]
pub(super) fn sealed(bytes: usize) -> Result<OwnedFd> {
    // SAFETY: the name ends with a zero and lives for ever, and the kernel only reads it.
    let number = checked(unsafe { memfd_create(c"beonux-handover".as_ptr(), CLOSE_ON_START | ALLOW_SEALING) })?;
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    let file = unsafe { File::from_raw_fd(number) };
    // SAFETY: only numbers are passed, and the file is open.
    let seal = |()| checked(unsafe { fcntl(file.as_raw_fd(), ADD_SEALS, FIXED) });
    file.set_len(bytes as u64).and_then(seal)?;
    Ok(file.into())
}

/// The shared memory as this process sees it.
///
/// The other process may write into it at any time, so there is never a Rust reference to
/// it, only raw copies.
#[derive(Debug)]
pub(super) struct Shared {
    start: NonNull<u8>,
    bytes: usize,
}

// SAFETY: the memory belongs to no thread. It is only used by raw copies, whose place the
// caller has to itself inside this process.
unsafe impl Send for Shared {}
// SAFETY: as above.
unsafe impl Sync for Shared {}

impl Shared {
    /// Map `bytes` of a file. The file must be as long, which [`sealed`] files stay for ever.
    pub(super) fn new(file: &OwnedFd, bytes: usize, write: bool) -> Result<Self> {
        let about = file.try_clone().and_then(|file| File::from(file).metadata())?;
        if about.len() < bytes as u64 {
            return Err(Error::other("the memory is shorter than it should be"));
        }
        let may = if write { READ | WRITE } else { READ };
        // SAFETY: the kernel chooses the address, so nothing of ours is replaced.
        let start = unsafe { mmap(std::ptr::null_mut(), bytes, may, SHARED, file.as_raw_fd(), 0) };
        match NonNull::new(start.cast::<u8>()) {
            Some(start) if start.as_ptr().addr() != usize::MAX => Ok(Self { start, bytes }),
            _ => Err(Error::last_os_error()),
        }
    }

    /// The address of a byte, for a reader that is not Rust, such as the graphics library.
    pub(super) fn at(&self, from: usize) -> *const u8 {
        assert!(from < self.bytes);
        // SAFETY: the address stays inside the mapping, as just checked.
        unsafe { self.start.as_ptr().add(from) }
    }

    /// Copy out of the memory.
    pub(super) fn read(&self, from: usize, into: &mut [u8]) {
        assert!(from <= self.bytes && into.len() <= self.bytes - from);
        // SAFETY: the source is inside the mapping, as just checked, and `into` is ours alone.
        // The other process may change the bytes meanwhile; any bytes are fine for `u8`.
        unsafe { std::ptr::copy_nonoverlapping(self.start.as_ptr().add(from), into.as_mut_ptr(), into.len()) }
    }

    /// Copy into the memory. Only for one that was made with `write`.
    pub(super) fn write(&self, from: usize, bytes: &[u8]) {
        assert!(from <= self.bytes && bytes.len() <= self.bytes - from);
        // SAFETY: the target is inside the mapping, as just checked, and `bytes` is not, as
        // no reference to the mapping exists.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.start.as_ptr().add(from), bytes.len()) }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: this is the mapping made in `new`, and nobody can use it any more.
        unsafe { munmap(self.start.as_ptr().cast(), self.bytes) };
    }
}

/// Give open files to a program that is about to start. It takes them with [`received`], in
/// the same order. Call this once for each program.
pub fn hand(command: &mut Command, files: Vec<OwnedFd>) {
    let numbers: Vec<String> = files.iter().map(|file| file.as_raw_fd().to_string()).collect();
    command.env(NAME, numbers.join(","));
    let keep_open = move || {
        #[cfg(target_os = "macos")]
        close_all_on_start();
        files.iter().try_for_each(|file| {
            // SAFETY: only numbers are passed, and the file is open.
            checked(unsafe { fcntl(file.as_raw_fd(), SET_FLAGS, 0 as c_int) }).map(drop)
        })
    };
    // SAFETY: between the start and the new program this only gives orders to the kernel, which is allowed there.
    unsafe { command.pre_exec(keep_open) };
}

/// No open file of this process goes on into the next program, also none that a library has left open. The lock of
/// Linux closes them later. On a Mac the system closes the new program in, and does not look at its open files.
#[cfg(target_os = "macos")]
fn close_all_on_start() {
    // SAFETY: it takes nothing and only says a number.
    for number in 3..unsafe { getdtablesize() } {
        // SAFETY: only numbers are passed. One that is not open gives an error, which says nothing here.
        unsafe { fcntl(number, SET_FLAGS, CLOSED_ON_START) };
    }
}

/// The open files from [`hand`].
///
/// # Errors
///
/// When none came, when one is not open, or when this is called a second time.
pub fn received() -> Result<Vec<OwnedFd>> {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::SeqCst) {
        return Err(Error::other("the open files were already taken"));
    }
    let named = std::env::var(NAME).map_err(Error::other)?;
    let numbers = numbers(&named).ok_or_else(|| Error::other("the open files are not named"))?;
    for &number in &numbers {
        // From now on a program that this one starts does not get them.
        // SAFETY: only numbers are passed. A number that is not open gives an error.
        checked(unsafe { fcntl(number, SET_FLAGS, CLOSED_ON_START) })?;
    }
    // SAFETY: the files are open, as just checked, they came from `hand`, whose word we take as
    // it started this program, each is named once, and this runs only once.
    Ok(numbers
        .into_iter()
        .map(|number| unsafe { OwnedFd::from_raw_fd(number) })
        .collect())
}

/// The numbers of open files in a text, each only once and none of the three standard ones.
fn numbers(text: &str) -> Option<Vec<RawFd>> {
    let numbers: Vec<RawFd> = text.split(',').map(|word| word.parse().ok()).collect::<Option<_>>()?;
    let once = |(at, number): (usize, &RawFd)| *number > 2 && !numbers[..at].contains(number);
    numbers.iter().enumerate().all(once).then_some(numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_files_are_named_once_and_never_the_standard_ones() {
        assert_eq!(numbers("7,3,12"), Some(vec![7, 3, 12]));
        for wrong in ["", "3,", "a", "2", "-1", "4,5,4", "99999999999"] {
            assert_eq!(numbers(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_size_can_never_change() {
        let file = File::from(sealed(5000).unwrap());
        let bytes = file.metadata().unwrap().len();
        // A Mac rounds up to whole pages, which are larger with an Apple processor.
        const WHOLE: [u64; 2] = if cfg!(target_os = "macos") {
            [8192, 16_384]
        } else {
            [5000, 5000]
        };
        assert!(WHOLE.contains(&bytes), "{bytes}");
        assert!(file.set_len(10).is_err() && file.set_len(90_000).is_err());
        #[cfg(target_os = "linux")]
        // SAFETY: only numbers are passed, and the file is open.
        assert!(checked(unsafe { fcntl(file.as_raw_fd(), ADD_SEALS, 8 as c_int) }).is_err());
    }

    #[test]
    fn one_side_sees_what_the_other_wrote_and_nothing_beside_it() {
        let file = sealed(100).unwrap();
        let (theirs, ours) = (
            Shared::new(&file, 100, true).unwrap(),
            Shared::new(&file, 100, false).unwrap(),
        );
        theirs.write(98, b"xy");
        let mut seen = [0; 3];
        ours.read(97, &mut seen);
        assert_eq!(&seen, b"\0xy");
        assert!(Shared::new(&file, 100_000, false).is_err());
        assert!(std::panic::catch_unwind(|| ours.read(98, &mut [0; 3])).is_err());
        assert!(std::panic::catch_unwind(|| theirs.write(101, b"")).is_err());
        assert!(std::panic::catch_unwind(|| theirs.write(98, b"xyz")).is_err());
        assert!(std::panic::catch_unwind(|| ours.at(100)).is_err());
    }
}
