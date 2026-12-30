// SPDX-License-Identifier: MIT OR Apache-2.0
//! A buffer that its graphics card is still writing to, for as long as the test wants.
//!
//! It comes from `vgem`, a graphics card that exists only inside Linux.
// Calls to the kernel that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

use std::ffi::{c_int, c_ulong};
use std::fs::{File, canonicalize, read_dir};
use std::io::Error;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

/// `DRM_IOCTL_MODE_CREATE_DUMB`
const MAKE: c_ulong = 0xC020_64B2;
/// `DRM_IOCTL_PRIME_HANDLE_TO_FD`
const HAND_OUT: c_ulong = 0xC00C_642D;
const READ_WRITE_CLOSED_AT_START: u32 = 0o2_000_002;
/// `DRM_IOCTL_VGEM_FENCE_ATTACH`
const BEGIN: c_ulong = 0xC010_6441;
const WRITING: u32 = 1;
/// `DRM_IOCTL_VGEM_FENCE_SIGNAL`
const END: c_ulong = 0x4008_6442;

unsafe extern "C" {
    fn ioctl(file: c_int, order: c_ulong, ...) -> c_int;
}

/// `struct drm_mode_create_dumb`
#[repr(C)]
#[derive(Default)]
struct Wish {
    height: u32,
    width: u32,
    bits: u32,
    flags: u32,
    number: u32,
    row: u32,
    bytes: u64,
}

/// The buffer, and the card that writes to it.
pub struct Stuck {
    pub buffer: OwnedFd,
    card: File,
    work: u32,
}

/// The card `vgem`, when Linux has loaded it.
fn card() -> Option<File> {
    let cards = read_dir("/sys/class/drm").ok()?.flatten();
    let mut names = cards.map(|card| card.file_name().into_string().unwrap_or_default());
    let name = names.find(|name| {
        let place = canonicalize(format!("/sys/class/drm/{name}"));
        name.starts_with("card") && place.is_ok_and(|place| place.iter().any(|part| part == "vgem"))
    })?;
    File::options()
        .read(true)
        .write(true)
        .open(format!("/dev/dri/{name}"))
        .ok()
}

/// Give an order to the card.
fn tell<T>(card: &File, order: c_ulong, words: &mut T) {
    // SAFETY: each order below goes with the structure the kernel expects for it.
    let done = unsafe { ioctl(card.as_raw_fd(), order, &raw mut *words) };
    assert!(done >= 0, "{order:x}: {}", Error::last_os_error());
}

/// A buffer for a picture of this size whose card has begun and does not end. Nothing
/// without `vgem`.
pub fn stuck(width: u32, height: u32) -> Option<Stuck> {
    let card = card()?;
    let mut wish = Wish {
        height: height + height / 2,
        width,
        bits: 8,
        ..Wish::default()
    };
    tell(&card, MAKE, &mut wish);
    assert_eq!(wish.row, width, "the card wants longer rows");
    let mut out = [wish.number, READ_WRITE_CLOSED_AT_START, 0];
    tell(&card, HAND_OUT, &mut out);
    // SAFETY: the kernel has just made this open file, and nobody else has it.
    let buffer = unsafe { OwnedFd::from_raw_fd(out[2] as c_int) };
    let mut begin = [wish.number, WRITING, 0, 0];
    tell(&card, BEGIN, &mut begin);
    let work = begin[2];
    Some(Stuck { buffer, card, work })
}

impl Stuck {
    /// The card has written the picture.
    pub fn finish(&self) {
        tell(&self.card, END, &mut [self.work, 0]);
    }
}
