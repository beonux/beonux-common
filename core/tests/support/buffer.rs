// SPDX-License-Identifier: MIT OR Apache-2.0
//! Buffers like those of a graphics card, made by Linux out of ordinary memory.
// Calls to the kernel that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

use std::ffi::{c_char, c_int, c_long, c_ulong, c_void};
use std::fs::File;
use std::io::{Error, Result};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::fs::FileExt;

use beonux_common::handover::card::{Card, Plane};
use beonux_common::handover::words::Points;

const ALLOW_SEALING: u32 = 2;
const ADD_SEALS: c_int = 1033;
const NOT_SHORTER: c_int = 2;
/// `UDMABUF_CREATE`
const MAKE: c_ulong = 0x4018_7542;
const READ: c_int = 1;
const SHARED: c_int = 1;

/// `struct udmabuf_create`
#[repr(C)]
struct Wish {
    memory: u32,
    flags: u32,
    start: u64,
    bytes: u64,
}

unsafe extern "C" {
    fn memfd_create(name: *const c_char, flags: u32) -> c_int;
    fn fcntl(file: c_int, order: c_int, ...) -> c_int;
    fn ioctl(file: c_int, order: c_ulong, ...) -> c_int;
    fn mmap(at: *mut c_void, bytes: usize, may: c_int, flags: c_int, file: c_int, start: c_long) -> *mut c_void;
    fn munmap(at: *mut c_void, bytes: usize) -> c_int;
}

/// A buffer, and the memory it is made of.
pub struct Made {
    pub buffer: OwnedFd,
    pub memory: File,
}

/// Make a buffer of `bytes`, a multiple of 4096. It fails without `/dev/udmabuf`.
pub fn make(bytes: u64) -> Result<Made> {
    let maker = File::options().read(true).write(true).open("/dev/udmabuf")?;
    // SAFETY: the name ends with a zero, and the kernel only reads it.
    let number = unsafe { memfd_create(c"beonux-try".as_ptr(), ALLOW_SEALING) };
    assert!(number >= 0, "{}", Error::last_os_error());
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    let memory = unsafe { File::from_raw_fd(number) };
    memory.set_len(bytes)?;
    // SAFETY: only numbers are passed, and the file is open.
    assert_eq!(unsafe { fcntl(number, ADD_SEALS, NOT_SHORTER) }, 0);
    let wish = Wish {
        memory: number as u32,
        flags: 1, // closed when a program starts
        start: 0,
        bytes,
    };
    // SAFETY: the kernel only reads the wish, which has the form it expects.
    let number = unsafe { ioctl(maker.as_raw_fd(), MAKE, &raw const wish) };
    if number < 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    let buffer = unsafe { OwnedFd::from_raw_fd(number) };
    Ok(Made { buffer, memory })
}

impl Made {
    /// Write this byte everywhere, as a decoder would write a picture.
    pub fn fill(&self, byte: u8) {
        let bytes = self.memory.metadata().unwrap().len();
        self.memory.write_all_at(&vec![byte; bytes as usize], 0).unwrap();
    }
}

/// The first and the last byte of a buffer.
pub fn ends(buffer: BorrowedFd<'_>, bytes: usize) -> [u8; 2] {
    // SAFETY: the kernel chooses the address, so nothing of ours is replaced.
    let start = unsafe { mmap(std::ptr::null_mut(), bytes, READ, SHARED, buffer.as_raw_fd(), 0) };
    assert_ne!(start.addr(), usize::MAX, "{}", Error::last_os_error());
    // SAFETY: both bytes are inside the mapping, and nobody uses it after it was taken away.
    unsafe {
        let seen = [0, bytes - 1].map(|at| start.cast::<u8>().add(at).read_volatile());
        munmap(start, bytes);
        seen
    }
}

/// A picture of this size with one row after the other, and the bytes of its buffer.
pub fn picture(width: u32, height: u32) -> (Card, u64) {
    let light = width * height;
    let [seen, colour] = [0, light].map(|start| Plane { start, row: width });
    let card = Card {
        points: Points::Nv12,
        width,
        height,
        order: 0,
        count: 2,
        planes: [seen, colour, Plane::default(), Plane::default()],
        colours: [1, 1, 1, 0],
    };
    (card, u64::from(light + light / 2).next_multiple_of(4096))
}
