// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hand-over in a process that the system holds to less than it needs.

use std::fs::File;
use std::io::ErrorKind;
use std::process::Command;

use beonux_common::handover::{Handover, Reader};

const PLACES: u8 = 3;
const SIZE: usize = 5056;

/// The system holds each of these processes to less than it needs. On a Mac the memory is no file, so its limit is
/// another one.
pub fn limits() {
    let all = [
        ("ulimit -n 64", "no room"),
        ("trap '' XFSZ; ulimit -f 100000", "no memory"),
    ];
    for (limit, how) in all.into_iter().take(if cfg!(target_os = "linux") { 2 } else { 1 }) {
        let mut shell = Command::new("sh");
        shell.args(["-c", &format!("{limit}; exec \"$0\" \"$1\"")]);
        shell.arg(std::env::current_exe().unwrap()).arg(how);
        assert!(shell.status().unwrap().success(), "{how}");
    }
}

/// No file may be so large, and so the memory cannot get its size.
pub fn no_memory() {
    assert!(Handover::new(PLACES, SIZE).is_ok());
    let error = Handover::new(PLACES, 1 << 30).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::FileTooLarge);
}

/// Whether it works with room for so many more open files.
fn works_with(free: usize, work: impl FnOnce() -> bool) -> bool {
    let mut all: Vec<File> = std::iter::from_fn(|| File::open("/dev/null").ok()).collect();
    all.truncate(all.len() - free);
    work()
}

/// Each step that opens a file fails once, and nothing else goes wrong.
pub fn no_room() {
    let window = |free| works_with(free, || Handover::new(PLACES, SIZE).is_ok());
    let reader = |free| {
        let files = Handover::new(PLACES, SIZE).unwrap().files;
        works_with(free, || Reader::new(files, PLACES, SIZE).is_ok())
    };
    let cards = |free| {
        let mut window = Handover::new(PLACES, SIZE).unwrap().window;
        works_with(free, || window.open_cards().is_ok())
    };
    let least = |works: &dyn Fn(usize) -> bool| {
        let all: Vec<bool> = (0..12).map(works).collect();
        assert!(all.is_sorted() && all[11], "{all:?}");
        all.iter().filter(|works| !**works).count()
    };
    // The memory, its second handle while it is measured, and two sockets with two ends.
    assert_eq!((least(&window), least(&reader), least(&cards)), (6, 1, 2));
}
