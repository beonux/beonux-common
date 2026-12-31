// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pieces go from one side to the other, also between two processes with the lock closed.
//!
//! This program has no test harness, as that starts threads before the lock can close. It
//! runs itself once as the locked process.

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
    use std::fs::File;
    use std::io::{ErrorKind, Write};
    use std::os::fd::{AsRawFd, OwnedFd, RawFd};
    use std::os::unix::net::UnixStream;
    use std::process::Command;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use beonux_common::handover::words::{Buffer, Order, Picture, Piece, Points, Samples, Sound, Word, Wrong};
    use beonux_common::handover::{Event, Handover, Held, Orders, Reader, Window, hand, received};
    use beonux_common::lock::{Rules, lock};

    const PLACES: u8 = 3;
    const SIZE: usize = 5056;
    /// 4000 bytes.
    const SOUND: Piece = Piece::Sound(Sound {
        samples: Samples::S16,
        channels: 2,
        rate: 48_000,
        frames: 1000,
    });
    /// 384 bytes.
    const PICTURE: Piece = Piece::Picture(Picture {
        points: Points::Nv12,
        width: 16,
        height: 16,
        row: 16,
        colours: [1, 1, 1, 0],
    });
    /// An app gives its own meaning to notes.
    const JUMP: u8 = 1;
    const DONE: u8 = 2;

    pub fn main() {
        match std::env::args().nth(1).as_deref() {
            None => {}
            Some("no room") => return no_room(),
            Some("no memory") => return no_memory(),
            Some("wrong files") => return assert!(received().is_err()),
            Some(_) => return locked_process(),
        }
        let tries: &[(&str, fn())] = &[
            ("a locked process fills the window", two_processes),
            ("a slow window makes the other side wait", slow_window),
            ("a jump frees whoever waits for a place", jump),
            ("a place comes back when it is not sent", not_sent),
            ("pictures leave a place for the sound", spare_places),
            ("a fast sound leaves a place for the pictures", fast_sound),
            ("a piece that does not fit is not sent", too_large),
            ("rubbish ends the film and not the window", rubbish),
            ("a side that is gone is noticed", gone),
            ("a window never waits for one that does not listen", deaf),
            ("a memory of an impossible size is refused", sizes),
            ("open files are taken once", taken_once),
            ("files that nobody handed over are refused", wrong_files),
            ("a buffer that does not come ends the film", no_buffer),
            ("a process with no room for a file gets an error", limits),
        ];
        for (name, attempt) in tries {
            attempt();
            println!("ok    {name}");
        }
    }

    fn pair() -> (Window, Reader, Orders) {
        let both = Handover::new(PLACES, SIZE).unwrap();
        let (reader, orders) = Reader::new(both.files, PLACES, SIZE).unwrap();
        (both.window, reader, orders)
    }

    /// The bytes of the piece with this number. No two pieces near each other are the same.
    fn pattern(number: u64) -> Vec<u8> {
        (0..4000).map(|at| (at as u64 * 7 + number * 13) as u8).collect()
    }

    fn send(reader: &Reader, turn: u32, number: u64) -> bool {
        let Some(mut room) = reader.room(turn, 0).unwrap() else {
            return false;
        };
        let (first, second) = (&pattern(number)[..1500], &pattern(number)[1500..]);
        room.write(1500, second).unwrap();
        room.write(0, first).unwrap();
        room.send(SOUND, number).unwrap();
        true
    }

    fn piece(window: &mut Window) -> (Held, u64) {
        match window.hear().unwrap() {
            Event::Piece(held, time) => (held, time),
            other => panic!("{other:?}"),
        }
    }

    fn content(held: &Held) -> Vec<u8> {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        bytes
    }

    /// It sends 500 pieces, then what the window asks for, and ends when the window does.
    fn locked_process() {
        let files = received().unwrap();
        let keep: Vec<RawFd> = files.iter().map(AsRawFd::as_raw_fd).collect();
        lock(&Rules {
            keep: &keep,
            ..Rules::default()
        })
        .unwrap();
        assert!(std::fs::File::open("/etc/hostname").is_err(), "the lock is open");
        let files: [OwnedFd; 3] = files.try_into().unwrap();
        let (reader, mut orders) = Reader::new(files, PLACES, SIZE).unwrap();
        // One thread always listens, as places come back only while somebody does.
        let (told, tell) = mpsc::channel();
        let listener = thread::spawn(move || while orders.hear().is_ok_and(|order| told.send(order).is_ok()) {});
        let first = reader.clone();
        let sender = thread::spawn(move || (0..500).take_while(|&number| send(&first, 0, number)).count());
        assert_eq!(tell.recv().unwrap(), Order::Turn(1));
        assert_eq!(tell.recv().unwrap(), Order::Note { about: JUMP, value: 40 });
        let sent = sender.join().unwrap() as u64;
        reader.note(1, DONE, sent).unwrap();
        assert!(send(&reader, 1, 40));
        reader.end(1).unwrap();
        listener.join().unwrap(); // the window is gone
    }

    fn two_processes() {
        let Handover { mut window, files } = Handover::new(PLACES, SIZE).unwrap();
        let mut command = Command::new(std::env::current_exe().unwrap());
        hand(command.arg("locked"), files.into());
        let mut child = command.spawn().unwrap();
        drop(command); // it still holds the ends of the other side
        for number in 0..300 {
            let (held, time) = piece(&mut window);
            assert_eq!((time, content(&held)), (number, pattern(number)));
            assert_eq!((held.piece(), held.bytes()), (SOUND, 4000));
        }
        window.remote().new_turn(JUMP, 40).unwrap();
        // What was sent before the jump is not heard any more.
        let Event::Note { about: DONE, value } = window.hear().unwrap() else {
            panic!("no answer to the jump");
        };
        assert!((300..=500).contains(&value), "{value}");
        let (held, time) = piece(&mut window);
        assert_eq!((time, content(&held)), (40, pattern(40)));
        assert!(matches!(window.hear().unwrap(), Event::End));
        drop((held, window));
        assert!(child.wait().unwrap().success());
    }

    fn slow_window() {
        let (mut window, reader, mut orders) = pair();
        thread::spawn(move || while orders.hear().is_ok() {});
        let (told, tell) = mpsc::channel();
        let sender = thread::spawn(move || {
            (0..5).for_each(|number| {
                assert!(send(&reader, 0, number));
                told.send(number).unwrap();
            });
        });
        let held: Vec<_> = (0..3).map(|_| piece(&mut window)).collect();
        assert_eq!(tell.iter().take(3).last(), Some(2));
        assert!(
            tell.recv_timeout(Duration::from_millis(50)).is_err(),
            "a fourth piece had no place"
        );
        drop(held);
        assert_eq!(tell.iter().collect::<Vec<_>>(), [3, 4]);
        sender.join().unwrap();
        assert_eq!((piece(&mut window).1, piece(&mut window).1), (3, 4));
    }

    fn jump() {
        let (mut window, reader, mut orders) = pair();
        assert!((0..3).all(|number| send(&reader, 0, number)));
        let held = piece(&mut window).0;
        let waiting = thread::spawn(move || (send(&reader, 0, 3), reader));
        assert_eq!(window.remote().new_turn(JUMP, 0).unwrap(), 1);
        assert_eq!(window.turn(), 0, "what the window holds is from before the jump");
        assert_eq!(orders.hear().unwrap(), Order::Turn(1));
        let (sent, reader) = waiting.join().unwrap();
        assert!(!sent, "the piece is not wanted any more");
        assert_eq!(orders.hear().unwrap(), Order::Note { about: JUMP, value: 0 });
        // Both old pieces go back unseen. The one that is held goes back later.
        reader.note(0, DONE, 7).unwrap(); // from before the jump, so nobody hears it
        reader.note(1, DONE, 0).unwrap();
        assert!(matches!(window.hear().unwrap(), Event::Note { about: DONE, value: 0 }));
        assert_eq!(window.turn(), 1);
        window.remote().note(DONE, 9).unwrap();
        assert_eq!(orders.hear().unwrap(), Order::Note { about: DONE, value: 9 });
        assert!(send(&reader, 1, 0) && send(&reader, 1, 0));
        drop(held);
        assert_eq!(piece(&mut window).1, 0);
    }

    fn not_sent() {
        let (_window, reader, _orders) = pair();
        for _ in 0..10 {
            drop(reader.room(0, 0).unwrap().unwrap());
        }
    }

    /// The window holds each picture until the sound has come to it.
    fn spare_places() {
        let (mut window, reader, mut orders) = pair();
        thread::spawn(move || while orders.hear().is_ok() {});
        let pictures = reader.clone();
        let sender = thread::spawn(move || {
            for time in 1..=5 {
                pictures.room(0, 1).unwrap().unwrap().send(PICTURE, time * 10).unwrap();
            }
        });
        let (mut waiting, mut shown) = (Vec::new(), 0);
        for now in 0..=50 {
            assert!(send(&reader, 0, now));
            take_until_the_sound(&mut window, &mut waiting, now);
            shown += waiting.iter().filter(|(_, time)| *time <= now).count();
            waiting.retain(|(_, time)| *time > now);
        }
        sender.join().unwrap();
        while shown + waiting.len() < 5 {
            waiting.push(piece(&mut window));
        }
        for spare in [PLACES, u8::MAX] {
            assert_eq!(reader.room(0, spare).unwrap_err().kind(), ErrorKind::InvalidInput);
        }
    }

    /// Keep the pictures that come before the sound of this moment.
    fn take_until_the_sound(window: &mut Window, waiting: &mut Vec<(Held, u64)>, now: u64) {
        loop {
            let (held, time) = piece(window);
            if held.piece() == SOUND {
                assert_eq!(time, now);
                return;
            }
            assert_eq!(held.pointer().addr() % 64, 0);
            waiting.push((held, time));
            assert!(waiting.len() < usize::from(PLACES), "the last place is for the sound");
        }
    }

    /// Of three places the sound gets one, so two are left and a picture may take one.
    fn fast_sound() {
        let (mut window, reader, mut orders) = pair();
        thread::spawn(move || while orders.hear().is_ok() {});
        let first = reader.room_for_sound(0, 1).unwrap().unwrap();
        let (tell, done) = mpsc::channel();
        let more = reader.clone();
        let sound = thread::spawn(move || {
            let second = more.room_for_sound(0, 1).unwrap().unwrap();
            tell.send(()).unwrap();
            second.send(SOUND, 1).unwrap();
        });
        assert!(
            done.recv_timeout(Duration::from_millis(50)).is_err(),
            "it took two places"
        );
        reader.room(0, 1).unwrap().unwrap().send(PICTURE, 0).unwrap();
        first.send(SOUND, 0).unwrap();
        // The next piece of sound comes when the window has given the place of the first back.
        let kinds: Vec<_> = (0..3).map(|_| piece(&mut window).0.piece()).collect();
        assert_eq!(kinds, [PICTURE, SOUND, SOUND]);
        sound.join().unwrap();
        for spare in [PLACES - 1, PLACES, u8::MAX] {
            let refused = reader.room_for_sound(0, spare).unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::InvalidInput);
        }
    }

    fn too_large() {
        let (mut window, reader, _orders) = pair();
        let mut room = reader.room(0, 0).unwrap().unwrap();
        room.write(SIZE - 1, &[1]).unwrap();
        assert!(room.write(SIZE, &[1]).is_err() && room.write(usize::MAX, &[1]).is_err());
        let large = Piece::Sound(Sound {
            samples: Samples::F32,
            channels: 2,
            rate: 48_000,
            frames: 1000,
        });
        assert!(room.send(large, 0).is_err());
        let none = Piece::Sound(Sound {
            samples: Samples::F32,
            channels: 0,
            rate: 48_000,
            frames: 1,
        });
        assert!(reader.room(0, 0).unwrap().unwrap().send(none, 0).is_err());
        assert!((0..3).all(|number| send(&reader, 0, number)), "the places came back");
        let (held, _) = piece(&mut window);
        let mut few = [0; 10];
        held.copy(&mut few);
        assert_eq!(few, pattern(0)[..10]);
        let mut many = vec![1; 4001];
        held.copy(&mut many);
        assert_eq!((&many[..4000], many[4000]), (&pattern(0)[..], 1));
        // SAFETY: the piece is held, the address is inside it, and one byte is copied.
        assert_eq!(unsafe { held.pointer().add(1).read_volatile() }, pattern(0)[1]);
    }

    /// The window, and the bare socket on which a hostile process can send anything.
    fn hostile() -> (Window, UnixStream, [OwnedFd; 2]) {
        let both = Handover::new(PLACES, SIZE).unwrap();
        let [memory, pieces, orders] = both.files;
        (both.window, pieces.into(), [memory, orders])
    }

    fn rubbish() {
        let wide = Picture {
            points: Points::Nv12,
            width: 1920,
            height: 1080,
            row: 1920,
            colours: [1, 1, 1, 0],
        };
        let word = |place, piece| Word::Piece { place, time: 0, piece }.write(0);
        for (bytes, why) in [
            ([255; 32], Wrong::Word),
            (word(PLACES, SOUND), Wrong::Place),
            (word(0, Piece::Picture(wide)), Wrong::Shape),
            (Word::End.write(1), Wrong::Turn),
        ] {
            let (mut window, mut socket, _rest) = hostile();
            socket.write_all(&bytes).unwrap();
            let error = window.hear().unwrap_err();
            assert_eq!(error.get_ref().unwrap().downcast_ref(), Some(&why));
            socket.write_all(&word(0, SOUND)).unwrap();
            assert!(window.hear().is_err(), "nothing is heard after a fault");
        }
    }

    fn gone() {
        let (mut window, reader, mut orders) = pair();
        assert!(send(&reader, 0, 0));
        let held = piece(&mut window).0;
        drop((reader, orders));
        assert_eq!(window.hear().unwrap_err().kind(), ErrorKind::UnexpectedEof);
        assert!(window.remote().note(DONE, 0).is_err());
        assert!(window.remote().new_turn(JUMP, 0).is_err());
        drop(held);

        // A record that was cut in the middle.
        let (mut window, mut socket, _rest) = hostile();
        socket.write_all(&[3; 5]).unwrap();
        drop(socket);
        assert_eq!(window.hear().unwrap_err().kind(), ErrorKind::UnexpectedEof);

        let (window, reader, listening) = pair();
        let room = reader.room(0, 0).unwrap().unwrap();
        drop((window, listening));
        assert!(room.send(SOUND, 0).is_err(), "nobody takes the piece");

        let (window, reader, mut listening) = pair();
        let waiting = reader.clone();
        assert!((0..3).all(|number| send(&reader, 0, number)));
        let waiting = thread::spawn(move || waiting.room(0, 0).is_err());
        drop(window);
        assert!(listening.hear().is_err() && waiting.join().unwrap());
        assert!(reader.room(0, 0).is_err() && reader.end(0).is_err());

        // An order that does not exist.
        let both = Handover::new(PLACES, SIZE).unwrap();
        let [memory, pieces, _] = both.files;
        let (mut strange, theirs) = UnixStream::pair().unwrap();
        (_, orders) = Reader::new([memory, pieces, theirs.into()], PLACES, SIZE).unwrap();
        strange.write_all(&[9; 16]).unwrap();
        assert!(orders.hear().is_err());
    }

    fn deaf() {
        let (mut window, _socket, _rest) = hostile();
        let remote = window.remote();
        let waiting = thread::spawn(move || window.hear().is_err());
        let mut sent = 0;
        let error = loop {
            match remote.note(DONE, 0) {
                Ok(()) => sent += 1,
                Err(error) => break error,
            }
            assert!(sent < 10_000_000, "the orders go nowhere and still find room");
        };
        assert_eq!(error.kind(), ErrorKind::WouldBlock);
        assert!(waiting.join().unwrap(), "the window stops listening as well");
    }

    fn sizes() {
        for (count, size) in [(0, 1), (33, 1), (1, 0), (2, usize::MAX), (1, usize::MAX - 63), (1, 100)] {
            assert_eq!(Handover::new(count, size).unwrap_err().kind(), ErrorKind::InvalidInput);
        }
        let both = Handover::new(1, 128).unwrap();
        assert!(Reader::new(both.files, 2, 128).is_err(), "the memory is shorter");
        let both = Handover::new(1, 128).unwrap();
        assert!(Reader::new(both.files, 0, 128).is_err(), "there is no place");
        // Linux has no room for this one in the addresses of a process.
        assert_eq!(Handover::new(1, 1 << 60).unwrap_err().kind(), ErrorKind::OutOfMemory);
        // The place for a picture of 16384 x 16384 with 10 bits costs nothing while it is empty.
        assert!(Handover::new(4, 805_306_368).is_ok());
    }

    fn taken_once() {
        // Nobody handed anything to this process.
        assert!(received().is_err() && received().is_err());
    }

    fn wrong_files() {
        for named in ["a film", "1000000"] {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.arg("wrong files").env("BEONUX_OPEN_FILES", named);
            assert!(command.status().unwrap().success(), "{named}");
        }
    }

    /// The window hears of a buffer, but the socket for buffers brings none.
    fn no_buffer() {
        // The picture may also be from before a jump, and then it goes straight back.
        for turn in [0, 1] {
            let (mut window, mut socket, _rest) = hostile();
            drop(window.open_cards().unwrap());
            (0..turn).for_each(|_| assert_eq!(window.remote().new_turn(JUMP, 0).unwrap(), 1));
            let (place, time, buffer) = (0, 0, Buffer::New);
            let word = Word::Card { place, time, buffer };
            socket.write_all(&word.write(0)).unwrap();
            let error = window.hear().unwrap_err();
            assert_eq!(error.get_ref().unwrap().downcast_ref(), Some(&Wrong::Word));
        }
    }

    /// Linux holds each of these processes to less than it needs.
    fn limits() {
        for (limit, how) in [
            ("ulimit -n 64", "no room"),
            ("trap '' XFSZ; ulimit -f 100000", "no memory"),
        ] {
            let mut shell = Command::new("sh");
            shell.args(["-c", &format!("{limit}; exec \"$0\" \"$1\"")]);
            shell.arg(std::env::current_exe().unwrap()).arg(how);
            assert!(shell.status().unwrap().success(), "{how}");
        }
    }

    /// No file may be so large, and so the memory cannot get its size.
    fn no_memory() {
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
    fn no_room() {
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
}
