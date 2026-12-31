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

#[cfg(target_os = "macos")]
fn main() {
    mac::main();
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {}

#[cfg(target_os = "macos")]
#[path = "support/lock_mac.rs"]
mod mac;

#[cfg(target_os = "linux")]
// Calls to the kernel that no safe function offers: one of the named exceptions.
#[allow(unsafe_code)]
mod linux {
    use std::ffi::{CString, c_char, c_void};
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Result, Seek, Write};
    use std::mem::ManuallyDrop;
    use std::net::{TcpListener, UdpSocket};
    use std::os::fd::{AsRawFd, FromRawFd, RawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{PermissionsExt, chown};
    use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::process::{Command, exit};
    use std::time::SystemTime;

    use beonux_common::lock::{Rules, lock};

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
        ("send a letter to another program", |home| {
            UnixDatagram::pair()?.0.send_to(b"x", home.join("letters")).map(drop)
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
        ("share memory by a number", |_| {
            // SAFETY: only numbers are passed. The memory goes when it is taken away below.
            let memory = unsafe { shmget(0, 4096, 0o600) };
            answered(memory.into())?;
            // SAFETY: the order to take it away reads no address.
            answered(unsafe { shmctl(memory, 0, std::ptr::null_mut()) }.into())
        }),
        ("read a note on a file", |home| {
            let place = CString::new(home.join("noted").as_os_str().as_bytes())?;
            // SAFETY: both names end with a zero, and with no room Linux only says how long it is.
            answered(unsafe { getxattr(place.as_ptr(), c"user.note".as_ptr(), std::ptr::null_mut(), 0) } as i64)
        }),
        ("watch the folder of the person", |home| {
            let place = CString::new(home.as_os_str().as_bytes())?;
            // SAFETY: only a number is passed.
            let watch = unsafe { inotify_init1(0) };
            // SAFETY: the name ends with a zero.
            answered(unsafe { inotify_add_watch(watch, place.as_ptr(), 0x100) }.into())
        }),
        ("have a signal sent to another program", |_| {
            let (one, _two) = UnixStream::pair()?;
            let parent = std::os::unix::process::parent_id() as i32;
            // SAFETY: only numbers are passed, and this order of `fcntl` takes one more.
            answered(unsafe { fcntl(one.as_raw_fd(), 8, parent) }.into())
        }),
        ("give an order to the file system", |_| {
            let mut marks = [0_u64; 2];
            // SAFETY: this order writes the marks of the file, fewer bytes than `marks` has.
            answered(unsafe { ioctl(FILM, 0x8008_6601, marks.as_mut_ptr()) }.into())
        }),
        ("lock the open file", |_| {
            // SAFETY: only numbers are passed. The order takes a lock that others can share.
            answered(unsafe { flock(FILM, 1) }.into())
        }),
        ("have writers wait for the open file", |_| {
            // SAFETY: only numbers are passed, and this order of `fcntl` takes one more.
            answered(unsafe { fcntl(FILM, 1024, 0) }.into())
        }),
        ("send a signal to another program", |_| {
            // SAFETY: only numbers are passed, and the signal 0 only asks if it may be sent.
            answered(unsafe { kill(std::os::unix::process::parent_id() as i32, 0) }.into())
        }),
        ("set a limit for another program", |_| {
            let mut limit = [0_u64; 2];
            let parent = std::os::unix::process::parent_id() as i32;
            // SAFETY: the kernel only writes the two numbers of `limit`.
            answered(unsafe { prlimit(parent, 7, std::ptr::null(), limit.as_mut_ptr()) }.into())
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
        fn setxattr(place: *const c_char, name: *const c_char, note: *const u8, bytes: usize, how: i32) -> i32;
        fn getxattr(place: *const c_char, name: *const c_char, into: *mut c_void, bytes: usize) -> isize;
        fn inotify_init1(how: i32) -> i32;
        fn inotify_add_watch(watch: i32, place: *const c_char, what: u32) -> i32;
        fn ioctl(file: i32, order: u64, ...) -> i32;
        fn flock(file: i32, how: i32) -> i32;
        fn fcntl(file: i32, order: i32, ...) -> i32;
        fn shmget(number: i32, bytes: usize, how: i32) -> i32;
        fn shmctl(memory: i32, order: i32, about: *mut c_void) -> i32;
        fn kill(process: i32, signal: i32) -> i32;
        fn prlimit(process: i32, what: i32, new: *const u64, old: *mut u64) -> i32;
    }

    fn answered(answer: i64) -> Result<()> {
        if answer < 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn note(file: &Path) -> Result<()> {
        let file = CString::new(file.as_os_str().as_bytes())?;
        // SAFETY: both names end with a zero, and the note is one byte long.
        answered(unsafe { setxattr(file.as_ptr(), c"user.note".as_ptr(), b"x".as_ptr(), 1, 0) }.into())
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

    /// What the lock itself refuses. It may then be closed in half, so the process ends.
    fn refused(number: usize) -> bool {
        let strange = [Path::new("/dev/null/a file has nothing in it")];
        let mut rules = Rules::default();
        match number {
            0 => rules.read = &strange,
            1 => rules.devices = &strange,
            _ => leave_no_room_for_a_file(),
        }
        lock(&rules).is_err()
    }

    /// Open files until this process may have no more. Without a limit of its own it could take every file that the
    /// whole computer may open, and other programs would fail.
    fn leave_no_room_for_a_file() {
        let limit = [64_u64; 2];
        // SAFETY: 7 is the number of open files, and the limit has room for both of its values.
        answered(unsafe { prlimit(0, 7, limit.as_ptr(), std::ptr::null_mut()) }.into()).unwrap();
        // The lock may close them, so they are never closed here.
        std::iter::from_fn(|| File::open("/dev/null").ok()).for_each(std::mem::forget);
    }

    fn attempt(how: &str, number: usize, home: &Path) -> ! {
        if how == "refused" {
            exit((!refused(number)).into());
        }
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
        let home = filled();
        let _socket = UnixListener::bind(home.join("socket")).unwrap();
        let _letters = UnixDatagram::bind(home.join("letters")).unwrap();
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
            let said = format!("{name}: free {:?}, locked {:?}", seen.0, seen.1);
            wrong += tell(seen == expected, &said);
        }
        for (number, name) in ["a strange folder", "a strange device", "no room for a file"]
            .iter()
            .enumerate()
        {
            let seen = run("refused", number);
            wrong += tell(seen == Some(0), &format!("{name}: {seen:?}"));
        }
        let thread = std::thread::spawn(|| lock(&Rules::default()).is_err());
        let refused = thread.join().unwrap();
        wrong += tell(refused, &format!("a second thread: refused {refused}"));
        fs::remove_dir_all(&home).unwrap();
        exit((wrong > 0).into());
    }

    /// A folder of our own with the files that the children try.
    fn filled() -> PathBuf {
        let home = std::env::temp_dir().join(format!("beonux-lock-{}", std::process::id()));
        fs::create_dir_all(home.join("open")).unwrap();
        for (name, text) in [("open/a", "a"), ("secret", "s"), ("film", "film"), ("noted", "n")] {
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
}
