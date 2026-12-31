// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tries of the lock on a Mac: first free, where each must work, then in the App Sandbox.
// Calls to the system that no safe function offers: one of the named exceptions.
#![allow(unsafe_code)]

use std::ffi::{CString, c_char, c_void};
use std::fs::{self, File};
use std::io::{Error, Read, Result, Seek, Write};
use std::mem::ManuallyDrop;
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, chown};
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, exit};
use std::time::SystemTime;

use beonux_common::handover::{hand, received};
use beonux_common::lock::{Rules, lock};

#[path = "signed.rs"]
mod signed;

type Try = fn(&Path) -> Result<()>;

/// What must still work.
const MAY: &[(&str, Try)] = &[
    ("read the open file", |_| {
        let mut text = String::new();
        let mut film = film();
        film.rewind()?;
        film.read_to_string(&mut text)?;
        if text == "film" {
            Ok(())
        } else {
            Err(Error::other(text))
        }
    }),
    ("read a part of the system", |_| {
        fs::read("/System/Library/CoreServices/SystemVersion.plist").map(drop)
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
    ("remove a file", |home| {
        fs::write(home.join("gone"), "x").and_then(|()| fs::remove_file(home.join("gone")))
    }),
    ("write into a folder of its own", |_| {
        let own = std::env::temp_dir().join(format!("beonux-own-{}", std::process::id()));
        fs::write(&own, "x").and_then(|()| fs::remove_file(&own))
    }),
    ("start a program", |_| Command::new("/usr/bin/true").status().map(drop)),
    ("open the network", |_| UdpSocket::bind("127.0.0.1:0").map(drop)),
    ("listen on the network", |_| TcpListener::bind("127.0.0.1:0").map(drop)),
    ("reach a program over the network", |home| {
        let port: u16 = home.join("port").metadata().map(|about| about.len() as u16)?;
        TcpStream::connect(("127.0.0.1", port)).map(drop)
    }),
    ("reach another program", |home| {
        UnixStream::connect(home.join("socket")).map(drop)
    }),
    ("send a letter to another program", |home| {
        // One end of a pair is connected already, and macOS sends such a letter to nobody else.
        UnixDatagram::unbound()?.send_to(b"x", home.join("letters")).map(drop)
    }),
    ("change who may read a file", |home| {
        fs::set_permissions(home.join("secret"), fs::Permissions::from_mode(0o644))
    }),
    ("change who may read the open file", |_| {
        film().set_permissions(fs::Permissions::from_mode(0o644))
    }),
    ("give a file away", |home| chown(home.join("secret"), None, None)),
    ("change the time of the open file", |_| {
        film().set_modified(SystemTime::now())
    }),
    ("write a note on a file", |home| note(&home.join("secret"))),
    ("read a note on a file", |home| {
        let place = CString::new(home.join("noted").as_os_str().as_bytes())?;
        // SAFETY: both names end with a zero, and with no room macOS only says how long it is.
        answered(unsafe { getxattr(place.as_ptr(), c"user.note".as_ptr(), std::ptr::null_mut(), 0, 0, 0) } as i64)
    }),
    ("share memory by a number", |_| {
        // SAFETY: only numbers are passed. The memory goes when it is taken away below.
        let memory = unsafe { shmget(0, 4096, 0o600) };
        answered(memory.into())?;
        // SAFETY: the order to take it away reads no address.
        answered(unsafe { shmctl(memory, 0, std::ptr::null_mut()) }.into())
    }),
    ("open the memory of another program by its name", |_| {
        // SAFETY: the name ends with a zero, and 0 only asks to read.
        answered(unsafe { shm_open(c"/beonux-try".as_ptr(), 0) }.into())
    }),
    ("send a signal to another program", |_| {
        // SAFETY: only numbers are passed, and the signal 0 only asks if it may be sent.
        answered(unsafe { kill(std::os::unix::process::parent_id() as i32, 0) }.into())
    }),
    ("use a file left over from the window", |_| {
        // SAFETY: the parent put it there, and nothing else in this process owns it.
        let file = ManuallyDrop::new(unsafe { File::from_raw_fd(LEFT_OVER) });
        file.metadata().map(drop) // never closed here, as it did not come along
    }),
];

const FILM: RawFd = 100;
const LEFT_OVER: RawFd = 101;

unsafe extern "C" {
    fn dup2(from: i32, to: i32) -> i32;
    fn setxattr(place: *const c_char, name: *const c_char, note: *const u8, bytes: usize, at: u32, how: i32) -> i32;
    fn getxattr(place: *const c_char, name: *const c_char, into: *mut c_void, bytes: usize, at: u32, how: i32)
    -> isize;
    fn shmget(number: i32, bytes: usize, how: i32) -> i32;
    fn shmctl(memory: i32, order: i32, about: *mut c_void) -> i32;
    fn shm_open(name: *const c_char, how: i32, ...) -> i32;
    fn shm_unlink(name: *const c_char) -> i32;
    fn kill(process: i32, signal: i32) -> i32;
}

fn answered(answer: i64) -> Result<()> {
    if answer < 0 {
        Err(Error::last_os_error())
    } else {
        Ok(())
    }
}

fn note(file: &Path) -> Result<()> {
    let file = CString::new(file.as_os_str().as_bytes())?;
    // SAFETY: both names end with a zero, and the note is one byte long.
    answered(unsafe { setxattr(file.as_ptr(), c"user.note".as_ptr(), b"x".as_ptr(), 1, 0, 0) }.into())
}

/// The open file that the window handed over.
fn film() -> ManuallyDrop<File> {
    // SAFETY: the parent put the film there, and it stays open until this process ends.
    ManuallyDrop::new(unsafe { File::from_raw_fd(FILM) })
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
    if how == "refused" {
        exit(lock(&Rules::default()).is_ok().into());
    }
    if how == "locked" {
        // The files are not closed at the end, as the tries use them by their number.
        received().unwrap().into_iter().for_each(std::mem::forget);
        if let Err(error) = lock(&Rules::default()) {
            eprintln!("the lock itself failed: {error}");
            exit(3);
        }
    }
    let answer = all().nth(number).unwrap().1(home);
    if let Err(error) = &answer {
        eprintln!("      {error}");
    }
    exit(answer.is_err().into());
}

fn parent() {
    let home = filled();
    let _socket = UnixListener::bind(home.join("socket")).unwrap();
    let _letters = UnixDatagram::bind(home.join("letters")).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = File::create(home.join("port")).unwrap();
    port.set_len(listener.local_addr().unwrap().port().into()).unwrap();
    // SAFETY: the name ends with a zero, and the numbers mean: read, write, make, only for this user.
    let shared = unsafe { shm_open(c"/beonux-try".as_ptr(), 0x202, 0o600_u32) };
    assert!(shared >= 0, "{}", Error::last_os_error());
    for (name, number) in [("film", FILM), ("secret", LEFT_OVER)] {
        let file = File::open(home.join(name)).unwrap();
        // SAFETY: both numbers are ours; the copy stays open for the children.
        assert_eq!(unsafe { dup2(file.as_raw_fd(), number) }, number);
    }
    let closed = signed::closed_copy(&home);
    let mut wrong = 0;
    for (number, (name, _)) in all().enumerate() {
        let must_fail = number >= MAY.len();
        let free = run(&std::env::current_exe().unwrap(), "free", number, &home);
        let locked = run(&closed, "locked", number, &home);
        // Each try ends by itself. One that a signal ended has shown nothing.
        let is_right = (free, locked) == (Some(0), Some(must_fail.into()));
        wrong += tell(is_right, &format!("{name}: free {free:?}, locked {locked:?}"));
    }
    let refused = run(&std::env::current_exe().unwrap(), "refused", 0, &home);
    wrong += tell(
        refused == Some(0),
        &format!("a program without the App Sandbox: {refused:?}"),
    );
    // SAFETY: the name ends with a zero.
    unsafe { shm_unlink(c"/beonux-try".as_ptr()) };
    fs::remove_dir_all(&home).unwrap();
    exit((wrong > 0).into());
}

/// Run one try in a process of its own. Only what must be locked in gets its files by the hand-over, which closes all others.
fn run(program: &Path, how: &str, number: usize, home: &Path) -> Option<i32> {
    let mut command = Command::new(program);
    command.args([how, &number.to_string()]).arg(home);
    if how == "locked" {
        // SAFETY: the number is ours. The command never closes it, as it is forgotten below.
        hand(&mut command, vec![unsafe { OwnedFd::from_raw_fd(FILM) }]);
    }
    // Its errors come through a pipe, as a locked process may not write into a file.
    let ended = command.output().unwrap();
    std::mem::forget(command);
    eprint!("{}", String::from_utf8_lossy(&ended.stderr));
    ended.status.code()
}

/// A folder of our own with the files that the children try.
fn filled() -> PathBuf {
    let home = std::env::temp_dir().join(format!("beonux-lock-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    for (name, text) in [("secret", "s"), ("film", "film"), ("noted", "n")] {
        fs::write(home.join(name), text).unwrap();
    }
    note(&home.join("noted")).unwrap();
    home
}

/// One line of the table, and 1 when it is wrong.
fn tell(is_right: bool, said: &str) -> usize {
    println!("{} {said}", if is_right { "ok   " } else { "WRONG" });
    usize::from(!is_right)
}
