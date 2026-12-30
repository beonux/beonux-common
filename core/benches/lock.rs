// SPDX-License-Identifier: MIT OR Apache-2.0
//! What it costs to lock a process in, and what each call costs from then on.

#![deny(unsafe_code)]
#![warn(missing_docs)]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    if std::env::args().any(|word| word == "locked") {
        return linux::locked();
    }
    linux::measure();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::hint::black_box;
    use std::os::unix::fs::FileExt;
    use std::path::Path;
    use std::process::Command;
    use std::time::Instant;

    use beonux_common::filter::{AARCH64, X86_64, program};
    use beonux_common::lock::{Rules, lock};

    const CALLS: u32 = 20_000;

    /// Nanoseconds for one short read, which goes through the whole filter.
    fn read_time(file: &std::fs::File) -> u128 {
        let start = Instant::now();
        for _ in 0..CALLS {
            file.read_at(black_box(&mut [0; 1]), 0).unwrap();
        }
        start.elapsed().as_nanos() / u128::from(CALLS)
    }

    /// A process of its own, as the lock never opens again: it tells three times.
    pub fn locked() {
        let file = std::fs::File::open("/dev/zero").unwrap();
        let free = read_time(&file);
        let start = Instant::now();
        let keep = [std::os::fd::AsRawFd::as_raw_fd(&file)];
        lock(&Rules {
            keep: &keep,
            read: &[Path::new("/usr")],
            devices: &[],
        })
        .unwrap();
        let taken = start.elapsed().as_nanos();
        println!("{taken} {free} {}", read_time(&file));
    }

    pub fn measure() {
        let me = std::env::current_exe().unwrap();
        let mut runs = [const { Vec::new() }; 3];
        for _ in 0..21 {
            let told = Command::new(&me).arg("locked").output().unwrap();
            let told = String::from_utf8(told.stdout).unwrap();
            for (all, one) in runs.iter_mut().zip(told.split_whitespace()) {
                all.push(one.parse::<u128>().unwrap());
            }
        }
        let start = Instant::now();
        for _ in 0..1000 {
            black_box((program(&X86_64, 1), program(&AARCH64, 1)));
        }
        let lists = start.elapsed().as_nanos() / 1000;
        let [taken, free, held] = runs.map(|mut all| {
            all.sort_unstable();
            all[all.len() / 2]
        });
        // The limits leave room for the slow and shared computers of the CI.
        for (name, time, limit) in [
            ("make both lists of steps", lists, 100_000),
            ("lock a process in", taken, 20_000_000),
            ("a short read, free", free, 20_000),
            ("a short read, locked in", held, 20_000),
        ] {
            println!("{name:<44} {time:>10} ns   limit {limit}");
            assert!(time < limit, "{name} is too slow");
        }
    }
}
