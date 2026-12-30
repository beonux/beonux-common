// SPDX-License-Identifier: MIT OR Apache-2.0
//! Buffers of the graphics card on their way from one process to the other.
// Calls to the kernel that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

use std::ffi::{c_int, c_long, c_short, c_uint, c_ulong, c_void};
use std::fs::File;
use std::io::{Error, ErrorKind, Result, Seek, SeekFrom};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::ptr;
use std::time::Duration;

const SOCKET: c_int = 1;
const OPEN_FILES: c_int = 1;
const DO_NOT_WAIT: c_int = 0x40;
const CLOSE_ON_START: c_int = 0x4000_0000;
const READABLE: c_short = 1;
/// The file system in which Linux keeps the buffers of graphics cards.
const BUFFERS: c_long = 0x444d_4142;

/// `struct iovec`
#[repr(C)]
struct Piece {
    start: *mut c_void,
    bytes: usize,
}

/// `struct cmsghdr` with one open file behind it.
#[repr(C, align(8))]
struct Attached {
    bytes: usize,
    level: c_int,
    kind: c_int,
    file: c_int,
}

/// Exactly one open file: with a few bytes more the kernel would let two in.
const ATTACHED: usize = 20;

/// `struct msghdr`
#[repr(C)]
struct Message {
    name: *mut c_void,
    name_bytes: c_uint,
    pieces: *mut Piece,
    piece_count: usize,
    attached: *mut Attached,
    attached_bytes: usize,
    flags: c_int,
}

/// `struct pollfd`
#[repr(C)]
struct Awaited {
    file: c_int,
    wanted: c_short,
    came: c_short,
}

unsafe extern "C" {
    fn sendmsg(socket: c_int, message: *const Message, flags: c_int) -> isize;
    fn recvmsg(socket: c_int, message: *mut Message, flags: c_int) -> isize;
    fn fstatfs(file: c_int, into: *mut c_long) -> c_int;
    fn poll(files: *mut Awaited, count: c_ulong, milliseconds: c_int) -> c_int;
}

/// Call `act` with a message that has these bytes and this place for an open file.
fn with_message(start: *mut u8, bytes: usize, attached: &mut Attached, act: impl Fn(*mut Message) -> isize) -> isize {
    let mut piece = Piece {
        start: start.cast(),
        bytes,
    };
    act(&mut Message {
        name: ptr::null_mut(),
        name_bytes: 0,
        pieces: &mut piece,
        piece_count: 1,
        attached,
        attached_bytes: ATTACHED,
        flags: 0,
    })
}

/// Send a record and an open file together.
pub(super) fn send(socket: &UnixStream, record: &[u8], file: BorrowedFd<'_>) -> Result<()> {
    let mut attached = Attached {
        bytes: ATTACHED,
        level: SOCKET,
        kind: OPEN_FILES,
        file: file.as_raw_fd(),
    };
    let sent = with_message(record.as_ptr().cast_mut(), record.len(), &mut attached, |message| {
        // SAFETY: every address in the message is that of a value that lives until the end of
        // this call, with its true length, and the kernel only reads them.
        unsafe { sendmsg(socket.as_raw_fd(), message, 0) }
    });
    // A record is so short that it goes whole or not at all.
    if sent < 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

/// Take in a record of `N` bytes and its open file. It must be there already.
///
/// # Errors
///
/// When nothing is there, or anything else than one record of this length with one file.
pub(super) fn received<const N: usize>(socket: &UnixStream) -> Result<([u8; N], OwnedFd)> {
    let mut record = [0; N];
    let mut attached = Attached {
        bytes: 0,
        level: 0,
        kind: 0,
        file: -1,
    };
    let came = with_message(record.as_mut_ptr(), N, &mut attached, |message| {
        // SAFETY: every address in the message is that of a value that lives until the end of
        // this call and is ours alone, with its true length.
        unsafe { recvmsg(socket.as_raw_fd(), message, DO_NOT_WAIT | CLOSE_ON_START) }
    });
    if came < 0 {
        return Err(Error::last_os_error());
    }
    let one = attached.level == SOCKET && attached.kind == OPEN_FILES && attached.bytes == ATTACHED;
    if !one {
        return Err(Error::from(ErrorKind::InvalidData));
    }
    // SAFETY: the kernel has just made this open file for us, and nobody else has it.
    let file = unsafe { OwnedFd::from_raw_fd(attached.file) };
    if usize::try_from(came) == Ok(N) {
        Ok((record, file))
    } else {
        Err(Error::from(ErrorKind::InvalidData))
    }
}

/// How many bytes a buffer of the graphics card has.
///
/// # Errors
///
/// When the file is anything else.
pub(super) fn size(file: &OwnedFd) -> Result<u64> {
    // `struct statfs` has 120 bytes, and the first number says which file system it is.
    let mut about: [c_long; 32] = [0; 32];
    // SAFETY: the file is open, and the kernel writes less than `about` has.
    let answer = unsafe { fstatfs(file.as_raw_fd(), about.as_mut_ptr()) };
    if answer < 0 || about[0] != BUFFERS {
        return Err(Error::from(ErrorKind::InvalidData));
    }
    file.try_clone()
        .and_then(|file| File::from(file).seek(SeekFrom::End(0)))
}

/// Wait until the card has finished writing into the buffer, but not longer than `within`.
/// False when it has not.
pub(super) fn ready(file: BorrowedFd<'_>, within: Duration) -> bool {
    let mut awaited = Awaited {
        file: file.as_raw_fd(),
        wanted: READABLE,
        came: 0,
    };
    let milliseconds = c_int::try_from(within.as_millis()).unwrap_or(c_int::MAX);
    // SAFETY: there is one file, it is open, and `awaited` is ours alone.
    unsafe { poll(&mut awaited, 1, milliseconds) };
    // When Linux could not wait, nothing came.
    awaited.came & READABLE != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::fd::AsFd;
    use std::time::Instant;

    #[test]
    fn a_record_brings_its_open_file() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (mut inside, outside) = UnixStream::pair().unwrap();
        assert_eq!(received::<4>(&ours).unwrap_err().kind(), ErrorKind::WouldBlock);
        send(&theirs, b"four", outside.as_fd()).unwrap();
        let (record, file) = received::<4>(&ours).unwrap();
        assert_eq!(&record, b"four");
        // It is the other end of the same pair.
        inside.write_all(b"x").unwrap();
        assert!(ready(file.as_fd(), Duration::ZERO));
        drop(ours);
        assert!(send(&theirs, b"four", outside.as_fd()).is_err());
    }

    #[test]
    fn a_record_without_a_file_or_of_another_length_is_refused() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(b"four").unwrap();
        assert_eq!(received::<4>(&ours).unwrap_err().kind(), ErrorKind::InvalidData);
        send(&theirs, b"two", ours.as_fd()).unwrap();
        assert_eq!(received::<4>(&ours).unwrap_err().kind(), ErrorKind::InvalidData);
        // Of a longer one the rest comes without a file.
        send(&theirs, b"six bytes", ours.as_fd()).unwrap();
        assert_eq!(&received::<4>(&ours).unwrap().0, b"six ");
        assert_eq!(received::<4>(&ours).unwrap_err().kind(), ErrorKind::InvalidData);
        drop(theirs);
        assert_eq!(received::<4>(&ours).unwrap_err().kind(), ErrorKind::InvalidData);
    }

    #[test]
    fn every_record_comes_with_its_own_file() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let ends: Vec<_> = (0..4).map(|_| UnixStream::pair().unwrap()).collect();
        for (number, (_, end)) in ends.iter().enumerate() {
            send(&theirs, &[number as u8; 4], end.as_fd()).unwrap();
        }
        for (number, (inside, _)) in ends.iter().enumerate() {
            let (record, file) = received::<4>(&ours).unwrap();
            assert_eq!(record, [number as u8; 4]);
            assert!(!ready(file.as_fd(), Duration::ZERO));
            (&*inside).write_all(b"x").unwrap();
            assert!(ready(file.as_fd(), Duration::ZERO), "it is this one");
        }
    }

    #[test]
    fn an_ordinary_file_is_no_buffer_of_the_card() {
        let file = OwnedFd::from(File::open("/proc/self/exe").unwrap());
        assert_eq!(size(&file).unwrap_err().kind(), ErrorKind::InvalidData);
    }

    #[test]
    fn nobody_waits_longer_than_allowed() {
        let (mut inside, outside) = UnixStream::pair().unwrap();
        let start = Instant::now();
        assert!(!ready(outside.as_fd(), Duration::from_millis(30)));
        assert!(start.elapsed() >= Duration::from_millis(30) && start.elapsed() < Duration::from_secs(5));
        inside.write_all(b"x").unwrap();
        assert!(ready(outside.as_fd(), Duration::MAX), "no wait when it is there");
    }
}
