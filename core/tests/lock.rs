// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a locked process can and cannot do, tried in a process of its own.
//!
//! This program has no test harness, as that starts threads. It runs itself once for each
//! try: first free, where the try must work, then locked in.

#![deny(unsafe_code)]
#![warn(missing_docs)]

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
// Calls to the kernel that no safe function offers: one of the named exceptions.
#[allow(unsafe_code)]
mod linux {
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Result, Seek, Write};
    use std::mem::ManuallyDrop;
    use std::net::{TcpListener, UdpSocket};
    use std::os::fd::{AsRawFd, FromRawFd, RawFd};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;
    use std::process::{Command, exit};

    use beonux_common::lock::{Rules, lock};

    type Try = fn(&Path) -> Result<()>;

    /// What must still work.
    const MAY: &[(&str, Try)] = &[
        ("read the open file", |_| {
            let mut text = String::new();
            // SAFETY: the parent put the film there, and nothing else in this process owns it.
            let mut film = unsafe { File::from_raw_fd(FILM) };
            film.rewind()?;
            film.read_to_string(&mut text)?;
            if text == "film" {
                Ok(())
            } else {
                Err(std::io::Error::other(text))
            }
        }),
        ("read a named folder", |home| {
            fs::read_dir(home.join("open"))
                .and_then(|_| fs::read(home.join("open/a")))
                .map(drop)
        }),
        ("use a named device", |_| {
            OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/null")?
                .write_all(b"x")
        }),
        ("start a thread", |_| {
            std::thread::Builder::new()
                .spawn(|| ())
                .map(|thread| thread.join().unwrap())
        }),
        ("talk over a pair", |_| {
            let (mut one, mut two) = UnixStream::pair()?;
            one.write_all(b"x")?;
            two.read_exact(&mut [0])
        }),
    ];

    /// What must work when free, and must fail when locked in.
    const MAY_NOT: &[(&str, Try)] = &[
        ("read a file of the person", |home| {
            fs::read(home.join("secret")).map(drop)
        }),
        ("list the folder of the person", |home| fs::read_dir(home).map(drop)),
        ("make a file", |home| fs::write(home.join("new"), "x")),
        ("write into a named folder", |home| fs::write(home.join("open/a"), "a")),
        ("remove a file", |home| {
            fs::write(home.join("gone"), "x").and_then(|()| fs::remove_file(home.join("gone")))
        }),
        ("use a device that is not named", |_| File::open("/dev/zero").map(drop)),
        ("start a program", |_| Command::new("/bin/true").status().map(drop)),
        ("open the network", |_| UdpSocket::bind("127.0.0.1:0").map(drop)),
        ("listen on the network", |_| TcpListener::bind("127.0.0.1:0").map(drop)),
        ("reach another program", |home| {
            UnixStream::connect(home.join("socket")).map(drop)
        }),
        ("use a file left over from the window", |_| {
            // SAFETY: the parent put it there, and nothing else in this process owns it.
            let file = ManuallyDrop::new(unsafe { File::from_raw_fd(LEFT_OVER) });
            file.metadata().map(drop) // never closed here, as the lock has done it
        }),
    ];

    const FILM: RawFd = 100;
    const LEFT_OVER: RawFd = 101;

    unsafe extern "C" {
        fn dup2(from: i32, to: i32) -> i32;
    }

    pub fn main() {
        let words: Vec<String> = std::env::args().collect();
        if let [_, how, number, home] = &words[..] {
            attempt(how, number.parse().unwrap(), Path::new(home));
        }
        parent();
    }

    fn all() -> impl Iterator<Item = (&'static str, Try)> {
        MAY.iter().chain(MAY_NOT).copied()
    }

    fn attempt(how: &str, number: usize, home: &Path) -> ! {
        if how == "locked" {
            let rules = Rules {
                keep: &[FILM, -1, 0],
                read: &[&home.join("open"), &home.join("missing")],
                devices: &[Path::new("/dev/null")],
            };
            if let Err(error) = lock(&rules) {
                eprintln!("the lock itself failed: {error}");
                exit(3);
            }
        }
        exit(all().nth(number).unwrap().1(home).is_err().into());
    }

    fn parent() {
        let home = std::env::temp_dir().join(format!("beonux-lock-{}", std::process::id()));
        fs::create_dir_all(home.join("open")).unwrap();
        for (name, text) in [("open/a", "a"), ("secret", "s"), ("film", "film")] {
            fs::write(home.join(name), text).unwrap();
        }
        let _socket = UnixListener::bind(home.join("socket")).unwrap();
        for (name, number) in [("film", FILM), ("secret", LEFT_OVER)] {
            let file = File::open(home.join(name)).unwrap();
            // SAFETY: both numbers are ours; the copy stays open for the children.
            assert_eq!(unsafe { dup2(file.as_raw_fd(), number) }, number);
        }
        let run = |how: &str, number: usize| {
            let me = std::env::current_exe().unwrap();
            Command::new(me)
                .args([how, &number.to_string()])
                .arg(&home)
                .status()
                .unwrap()
                .code()
        };
        let mut wrong = 0;
        for (number, (name, _)) in all().enumerate() {
            let expected = (Some(0), Some((number >= MAY.len()).into()));
            let seen = (run("free", number), run("locked", number));
            wrong += usize::from(seen != expected);
            println!(
                "{} {name}: free {:?}, locked {:?}",
                if seen == expected { "ok   " } else { "WRONG" },
                seen.0,
                seen.1
            );
        }
        let thread = std::thread::spawn(|| lock(&Rules::default()).is_err());
        let refused = thread.join().unwrap();
        println!(
            "{} a second thread: refused {refused}",
            if refused { "ok   " } else { "WRONG" }
        );
        fs::remove_dir_all(&home).unwrap();
        exit((wrong > 0 || !refused).into());
    }
}
