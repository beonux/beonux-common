// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pictures stay in buffers of the graphics card, also between two processes with the lock
//! closed.
//!
//! The buffers come from `/dev/udmabuf`, so no graphics card is needed. Like `handover.rs`
//! this program runs itself once as the locked process.
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(target_os = "linux")]
mod support {
    pub mod buffer;
    pub mod stuck;
}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::File;
    use std::io::{ErrorKind, Write};
    use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
    use std::os::unix::net::{UnixDatagram, UnixStream};
    use std::process::Command;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread;
    use std::time::{Duration, Instant};

    use beonux_common::handover::card::Card;
    use beonux_common::handover::words::{Buffer, Order, WORD, Word, Wrong};
    use beonux_common::handover::{Cards, Event, Handover, HeldCard, Orders, Reader, Shown, Window, hand, received};
    use beonux_common::lock::{Rules, lock};

    use super::support::buffer::{Made, ends, make, picture};
    use super::support::stuck::stuck;

    const BUFFERS: u8 = 4;
    const PICTURES: u8 = 60;

    pub fn main() {
        if std::env::args().nth(1).is_some() {
            return locked_process();
        }
        if let Err(error) = make(4096) {
            println!("not tried: /dev/udmabuf cannot be used ({error})");
            assert!(std::env::var_os("CI").is_none(), "the CI must try it");
            return;
        }
        let tries: &[(&str, fn())] = &[
            ("a locked process shows pictures without a copy", two_processes),
            ("a buffer comes back when the picture was drawn", comes_back),
            ("the decoder waits while the window has enough", enough),
            ("a jump frees the decoder", jump),
            ("a window that is gone is noticed", gone),
            ("new buffers take the place of the old ones", new_buffers),
            ("a decoder may have more buffers than there are numbers", many_buffers),
            ("a picture that does not fit is copied", copied),
            ("rubbish ends the film and not the window", rubbish),
        ];
        for (name, attempt) in tries {
            attempt();
            println!("ok    {name}");
        }
        if unfinished() {
            println!("ok    a card that never ends costs one picture and not the window");
        } else {
            println!("not tried: a card that never ends, as this needs `modprobe vgem`");
        }
    }

    /// The card never ends the first picture. False when there is no such card here.
    fn unfinished() -> bool {
        let (card, bytes) = picture(64, 64);
        let Some(first) = stuck(64, 64) else {
            return false;
        };
        let (mut both, second) = (both(2), make(bytes).unwrap());
        let shown = both.cards.show(0, &card, first.buffer.as_fd(), (), 0);
        assert_eq!(shown.unwrap(), Shown::Sent);
        assert_eq!(show(&mut both.cards, 0, &card, &second, 1), Shown::Sent);
        let (held, limit) = (heard(&mut both.window).0, Duration::from_millis(20));
        let start = Instant::now();
        assert!(!held.is_ready(limit), "nobody has finished it");
        assert!((limit..limit * 20).contains(&start.elapsed()));
        let (next, time) = heard(&mut both.window);
        assert!(next.is_ready(Duration::ZERO) && time == 1);
        first.finish();
        assert!(held.is_ready(Duration::ZERO));
        true
    }

    /// Both sides in one process.
    struct Both {
        window: Window,
        reader: Reader,
        cards: Cards,
        orders: Orders,
    }

    fn both(most: u8) -> Both {
        let Handover { mut window, files } = Handover::new(1, 64).unwrap();
        let theirs = window.open_cards().unwrap();
        let (reader, orders) = Reader::new(files, 1, 64).unwrap();
        let cards = reader.cards(theirs, most).unwrap();
        Both {
            window,
            reader,
            cards,
            orders,
        }
    }

    fn buffers(count: u8, bytes: u64) -> Vec<Made> {
        (0..count).map(|_| make(bytes).unwrap()).collect()
    }

    /// Says when it is dropped, as a decoder notices that its buffer is free again.
    struct Tell(u8, Sender<u8>);

    impl Drop for Tell {
        fn drop(&mut self) {
            let _ = self.1.send(self.0);
        }
    }

    fn heard(window: &mut Window) -> (HeldCard, u64) {
        match window.hear().unwrap() {
            Event::Card(held, time) => (held, time),
            other => panic!("{other:?}"),
        }
    }

    /// It writes 60 pictures into four buffers and shows them.
    fn locked_process() {
        let mut files = received().unwrap();
        let keep: Vec<RawFd> = files.iter().map(AsRawFd::as_raw_fd).collect();
        lock(&Rules {
            keep: &keep,
            ..Rules::default()
        })
        .unwrap();
        assert!(File::open("/etc/hostname").is_err(), "the lock is open");
        let made: Vec<Made> = (0..BUFFERS)
            .map(|_| Made {
                memory: files.pop().unwrap().into(),
                buffer: files.pop().unwrap(),
            })
            .collect();
        let theirs = files.pop().unwrap();
        let files: [OwnedFd; 3] = files.try_into().unwrap();
        let (reader, mut orders) = Reader::new(files, 1, 64).unwrap();
        let mut cards = reader.cards(theirs, 3).unwrap();
        let listener = thread::spawn(move || while orders.hear().is_ok() {});
        let (tell, free) = channel();
        (0..BUFFERS).for_each(|at| tell.send(at).unwrap());
        for number in 0..PICTURES {
            let at = free.recv().unwrap();
            let one = &made[usize::from(at)];
            one.fill(number);
            let keep = Tell(at, tell.clone());
            let shown = cards.show(0, &picture(64, 64).0, one.buffer.as_fd(), keep, number.into());
            assert_eq!(shown.unwrap(), Shown::Sent);
        }
        reader.end(0).unwrap();
        listener.join().unwrap(); // the window is gone
    }

    fn two_processes() {
        let Handover { mut window, files } = Handover::new(1, 64).unwrap();
        let (card, bytes) = picture(64, 64);
        let mut all = Vec::from(files);
        all.push(window.open_cards().unwrap());
        for Made { buffer, memory } in buffers(BUFFERS, bytes) {
            all.extend([buffer, memory.into()]);
        }
        let mut command = Command::new(std::env::current_exe().unwrap());
        hand(command.arg("locked"), all);
        let mut child = command.spawn().unwrap();
        drop(command); // it still holds the ends of the other side
        let mut before = None;
        for number in 0..PICTURES {
            let (held, time) = heard(&mut window);
            assert!(held.is_ready(Duration::from_secs(1)));
            assert_eq!((time, held.card()), (number.into(), card));
            assert_eq!(ends(held.file(), bytes as usize), [number; 2]);
            // A window shows a picture until the next one is there.
            before = Some(held);
        }
        assert!(matches!(window.hear().unwrap(), Event::End));
        drop((before, window));
        assert!(child.wait().unwrap().success());
    }

    fn show(cards: &mut Cards, turn: u32, card: &Card, made: &Made, time: u64) -> Shown {
        cards.show(turn, card, made.buffer.as_fd(), (), time).unwrap()
    }

    fn comes_back() {
        let mut both = both(2);
        let (card, bytes) = picture(64, 64);
        let one = make(bytes).unwrap();
        let (tell, free) = channel();
        let shown = both.cards.show(0, &card, one.buffer.as_fd(), Tell(7, tell), 0);
        assert_eq!(shown.unwrap(), Shown::Sent);
        assert!(format!("{:?}", both.reader).contains("lent: Places(1)"));
        let held = heard(&mut both.window).0;
        // The same buffer again: waiting for it could take for ever.
        assert_eq!(show(&mut both.cards, 0, &card, &one, 1), Shown::Copy);
        assert!(free.try_recv().is_err());
        drop(held);
        both.window.remote().note(1, 2).unwrap();
        assert_eq!(both.orders.hear().unwrap(), Order::Note { about: 1, value: 2 });
        assert_eq!(free.try_recv(), Ok(7));
        assert_eq!(show(&mut both.cards, 0, &card, &one, 1), Shown::Sent);
        assert_eq!(heard(&mut both.window).1, 1);
        for most in [0, 32, 255] {
            let (socket, _other) = UnixDatagram::pair().unwrap();
            let refused = both.reader.cards(socket.into(), most).unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::InvalidInput);
        }
    }

    fn enough() {
        let Both {
            mut window,
            mut cards,
            mut orders,
            reader: _reader,
        } = both(2);
        thread::spawn(move || while orders.hear().is_ok() {});
        let (card, bytes) = picture(64, 64);
        let (told, tell) = channel();
        let sender = thread::spawn(move || {
            for (time, made) in buffers(3, bytes).iter().enumerate() {
                assert_eq!(show(&mut cards, 0, &card, made, time as u64), Shown::Sent);
                told.send(time).unwrap();
            }
        });
        let held = (heard(&mut window), heard(&mut window));
        assert_eq!((tell.recv(), tell.recv()), (Ok(0), Ok(1)));
        assert!(waits(&tell), "a third buffer went to the window");
        drop(held);
        assert_eq!((tell.recv(), heard(&mut window).1), (Ok(2), 2));
        sender.join().unwrap();
    }

    fn waits<T>(tell: &Receiver<T>) -> bool {
        tell.recv_timeout(Duration::from_millis(50)).is_err()
    }

    fn jump() {
        let mut both = both(2);
        let (card, bytes) = picture(64, 64);
        let made = buffers(3, bytes);
        for (time, one) in (0..).zip(&made[..2]) {
            assert_eq!(show(&mut both.cards, 0, &card, one, time), Shown::Sent);
        }
        let held = heard(&mut both.window).0;
        let mut cards = both.cards;
        let waiting = thread::spawn(move || (show(&mut cards, 0, &card, &made[2], 2), cards, made));
        both.window.remote().new_turn(1, 0).unwrap();
        assert_eq!(both.orders.hear().unwrap(), Order::Turn(1));
        let (shown, mut cards, made) = waiting.join().unwrap();
        assert_eq!(shown, Shown::Old, "the picture is not wanted any more");
        // The second one was not heard yet. It goes back unseen, but its buffer is known now.
        drop(held);
        thread::spawn(move || while both.orders.hear().is_ok() {});
        both.reader.note(1, 5, 5).unwrap();
        assert!(matches!(
            both.window.hear().unwrap(),
            Event::Note { about: 5, value: 5 }
        ));
        assert_eq!(show(&mut cards, 1, &card, &made[2], 0), Shown::Sent);
        assert_eq!(heard(&mut both.window).1, 0);
        while show(&mut cards, 1, &card, &made[1], 1) == Shown::Copy {
            thread::yield_now(); // it is on its way back
        }
        assert_eq!(heard(&mut both.window).1, 1);
    }

    fn gone() {
        let mut both = both(1);
        let (card, bytes) = picture(64, 64);
        let made = buffers(2, bytes);
        drop(both.window);
        let (tell, free) = channel();
        let shown = both.cards.show(0, &card, made[0].buffer.as_fd(), Tell(1, tell), 0);
        assert!(shown.is_err() && free.try_recv() == Ok(1), "nobody needs the buffer");
        assert!(both.orders.hear().is_err());
        assert!(both.cards.show(0, &card, made[1].buffer.as_fd(), (), 0).is_err());
    }

    /// How many buffers this process has open.
    fn open_buffers() -> usize {
        let files = std::fs::read_dir("/proc/self/fd").unwrap();
        let named = files.filter_map(|file| std::fs::read_link(file.unwrap().path()).ok());
        named.filter(|name| name.to_string_lossy().contains("dmabuf")).count()
    }

    fn new_buffers() {
        let mut both = both(3);
        let (small, bytes) = picture(64, 64);
        let old = buffers(2, bytes);
        for (time, one) in (0..).zip(&old) {
            assert_eq!(show(&mut both.cards, 0, &small, one, time), Shown::Sent);
        }
        let first = heard(&mut both.window).0;
        drop(heard(&mut both.window));
        // The film goes on in another size.
        let (large, bytes) = picture(128, 64);
        let new = make(bytes).unwrap();
        new.fill(9);
        old[0].fill(3);
        assert_eq!(show(&mut both.cards, 0, &large, &new, 2), Shown::Sent);
        assert_eq!(open_buffers(), 2 + 2 + 1, "ours, those of the window, and the new one");
        let (held, time) = heard(&mut both.window);
        assert_eq!((held.card(), time), (large, 2));
        assert_eq!(
            open_buffers(),
            2 + 1 + 2,
            "the window has closed the one it does not show"
        );
        assert_eq!(ends(held.file(), bytes as usize), [9; 2]);
        assert_eq!(
            (first.card(), ends(first.file(), 4096)),
            (small, [3; 2]),
            "it is still shown"
        );
    }

    fn many_buffers() {
        let mut both = both(1);
        let (card, bytes) = picture(64, 16);
        let made = buffers(40, bytes);
        for (time, one) in made.iter().chain(&made).enumerate() {
            one.fill(time as u8);
            assert_eq!(show(&mut both.cards, 0, &card, one, time as u64), Shown::Sent);
            let (held, now) = heard(&mut both.window);
            assert_eq!((now, ends(held.file(), 4096)), (time as u64, [time as u8; 2]));
            drop(held);
            both.window.remote().note(0, 0).unwrap();
            both.orders.hear().unwrap();
        }
    }

    fn copied() {
        let mut both = both(1);
        let (card, _) = picture(64, 64);
        let short = make(4096).unwrap();
        assert_eq!(show(&mut both.cards, 0, &card, &short, 0), Shown::Copy);
        let (pipe, _other) = UnixStream::pair().unwrap();
        assert!(both.cards.show(0, &card, pipe.as_fd(), (), 0).is_err());
    }

    /// The window, and the bare sockets on which a hostile process can send anything.
    struct Hostile {
        window: Window,
        words: UnixStream,
        cards: OwnedFd,
        _rest: [OwnedFd; 2],
    }

    fn hostile() -> Hostile {
        let Handover { mut window, files } = Handover::new(1, 64).unwrap();
        let cards = window.open_cards().unwrap();
        let [memory, words, orders] = files;
        Hostile {
            window,
            words: words.into(),
            cards,
            _rest: [memory, orders],
        }
    }

    fn refused(window: &mut Window, mut words: &UnixStream, word: &[u8; WORD], why: Wrong) {
        words.write_all(word).unwrap();
        let error = window.hear().unwrap_err();
        assert_eq!(error.get_ref().unwrap().downcast_ref(), Some(&why));
        words.write_all(&Word::End.write(0)).unwrap();
        assert!(window.hear().is_err(), "nothing is heard after a fault");
    }

    fn rubbish() {
        let word = |place, buffer| Word::Card { place, time: 0, buffer }.write(0);
        for (record, why) in [
            (word(0, Buffer::Known), Wrong::Place),
            (word(32, Buffer::New), Wrong::Place),
            (word(255, Buffer::First), Wrong::Place),
            (word(0, Buffer::New), Wrong::Word), // no buffer came
            (word(0, Buffer::First), Wrong::Word),
        ] {
            let mut one = hostile();
            refused(&mut one.window, &one.words, &record, why);
        }
        // Cards that the window never asked for.
        let Handover { mut window, files } = Handover::new(1, 64).unwrap();
        let [_memory, words, _orders] = files;
        refused(&mut window, &words.into(), &word(0, Buffer::First), Wrong::Place);

        // A buffer for another number: the honest side names it 0, the word says 1.
        let (card, bytes) = picture(64, 64);
        let made = make(bytes).unwrap();
        let mut one = hostile();
        let mut honest = both(1);
        let mut cards = honest.reader.cards(one.cards, 1).unwrap();
        assert_eq!(show(&mut cards, 0, &card, &made, 0), Shown::Sent);
        refused(&mut one.window, &one.words, &word(1, Buffer::First), Wrong::Word);
        // Its own window got a word without a buffer.
        assert!(honest.window.hear().is_err());

        // An ordinary memory of the right size is no buffer of the card.
        let mut one = both(1);
        let memory = made.memory.as_fd();
        assert_eq!(one.cards.show(0, &card, memory, (), 0).unwrap(), Shown::Sent);
        let error = one.window.hear().unwrap_err();
        assert_eq!(error.get_ref().unwrap().downcast_ref(), Some(&Wrong::Shape));
    }
}
