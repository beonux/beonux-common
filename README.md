<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# beonux-common

The code that the Beonux apps share, in Rust. It runs on other Linux desktops too.

**In preparation.** Five parts are ready to be tried: the lock, the hand-over, the fields, the texts and the look.

## The lock

Preview, Video Player and Audio Player open files that come from strangers. The window opens such a file and hands it to a second process, and that process locks itself in before it reads the first byte. A damaged file can then stop that process, but it finds no files, no network and no other program.

```rust
use std::path::Path;
use beonux_common::lock::{Rules, lock};

let rules = Rules {
    keep: &[film],                                 // this open file, and no other
    read: &[Path::new("/usr/lib")],                // folders to read
    devices: &[Path::new("/dev/dri/renderD128")],  // the graphics chip
};
lock(&rules)?; // from here on there is no way back
```

| A locked process may | It may not |
| :--- | :--- |
| Use the files it was handed | Use any other file that was still open |
| Read the folders that were named | Read, list, write or remove anything else |
| Use the devices that were named | Use other devices, or type into a terminal |
| Start threads | Start a program or another process |
| Talk over sockets it already has | Open the network, or reach another program |

It uses Landlock and seccomp, two parts of Linux, and calls them directly: the crate needs no other package. It needs Linux 6.2 or later on a 64-bit Intel, AMD or Arm processor. On an older one `lock` says no, and the app must not read the file.

What GStreamer needs to play a film behind this lock, tried on one AMD computer with GStreamer 1.28.10; other graphics chips were not tried:

| Rule | With the processor | With the graphics chip, in addition |
| :--- | :--- | :--- |
| `read` | `/usr/lib` and a list of plugins made before | `/sys/class`, and the one folder that `/sys/class/drm/renderD128` points to |
| `devices` | none | `/dev/dri/renderD128` |

Limits: a thread of the process may still use all the memory and the processor, and an open file that is handed over can be used in full.

## The hand-over

The locked process has no way to the screen or the speakers. It writes finished pictures, sound and other bytes, such as the words under a film, into a memory that it shares with the window, and the window shows and plays them.

```rust
use beonux_common::handover::{Event, Handover, hand};

let Handover { mut window, files } = Handover::new(8, largest_picture.next_multiple_of(64))?;
hand(&mut command, files.into()); // the locked process takes them with `received`
let mut child = command.spawn()?;
drop(command);
while let Event::Piece(picture, due) = window.hear()? {
    // Draw it when it is due. Its place goes back when `picture` is dropped.
}
```

One hand-over carries the pictures and the sound of a film. The window holds a picture until the sound has come to it, so the locked process leaves spare places when it asks for a picture: `reader.room(turn, 2)`. The sound asks with `reader.room_for_sound(turn, 2)` and leaves room for a picture in turn. Without both, each could wait for the other for ever.

| The locked process may | It may not |
| :--- | :--- |
| Fill a place that is free | Use a place that the window still holds |
| Send up to 256 records in a row that the window has no use for | Go on with them for ever |
| Send a picture or a sound that fits into its place | Send numbers that make no picture or sound |
| Change a picture while it is drawn, which gives a wrong picture | Change the size of the memory |
| Stop, or send rubbish, which ends the film | Stop the window, or make it wait |

Every piece, bytes too, needs a place that the window has given back, so the window sets the pace. The window never reads a number from the shared memory. In the locked process one thread must always listen to the orders of the window, as they bring the places back.

In a virtual machine on an Apple computer, 29 December 2026, locking a process took 0.17 ms, and a short read then took 196 ns instead of 178 ns.

On a Ryzen AI 9 HX 370, the same day, a picture of 3840 x 2160 took about 3 ms, with one copy on each side.

### Pictures on the graphics card

A decoder on the graphics card writes into a few buffers there, again and again. They can go to the window as they are, without a copy:

```rust,ignore
let theirs = window.open_cards()?;              // the window, before the other process starts
let mut cards = reader.cards(theirs, 5)?;       // the locked process: the window may have 5 at a time
cards.show(turn, &card, file, sample, time)?;   // `sample` is dropped when the picture was drawn
```

The window hears `Event::Card`. It asks `is_ready` with a limit, draws from the file and drops the picture. `show` answers `Shown::Copy` when a picture cannot go this way. It then goes through the memory like any other, so keep that way open.

| The locked process may | It may not |
| :--- | :--- |
| Name a buffer that came before or comes now | Name one that the window still has, or never got |
| Send a buffer of a graphics driver | Send any other file |
| Say where light and colour lie inside the buffer | Say that they lie outside |
| Send a picture that never gets ready, which costs that picture | Make the window wait longer than it wants |

Limits: only the graphics driver knows where the card has packed something, so it must check that itself. A decoder that was taken over can also keep the graphics card busy, as it needs the card for its work.

A film of 3840 x 2160 at 60 pictures per second took 1.0 ms of processor time per picture in the locked process and 1.9 ms in the window, on the same Ryzen AI 9 HX 370.

## Fields

Some things are neither pictures nor sound: the title of a film, or the list of its sounds. `fields` puts numbers and texts one after another into bytes for the hand-over, or for a file of the app, and takes them apart again.

```rust
use beonux_common::fields::{Reader, Writer};

let mut writer = Writer::default();
writer.add_number(2);
writer.add_text("Commentary", 200); // at most 200 bytes, up to a whole letter
let bytes = writer.bytes();

let mut reader = Reader::new(&bytes);
assert_eq!(reader.number(), Some(2));
assert_eq!(reader.text(200), Some("Commentary"));
assert!(reader.is_over());
```

The bytes may come from a stranger. The reader gives a number or a text that lies inside them, or nothing. What a number means, and whether it can be, is up to the app.

## Texts

`texts` is a crate of its own, without any package. An app is written in English and brings a table with one text in each line. A text that is not in the table stays English.

```rust,ignore
let language = beonux_texts::Language::chosen("Page {} of {} = Page {} sur {}");
language.say("Page 3 of 12"); // "Page 3 sur 12" for a person who chose French
```

## Look

`look` is the crate for windows. It needs GTK 4.16 or later and Rust 1.92, and the locked process of an app never loads it.

```rust,ignore
app.connect_startup(|_| beonux_look::style::install(include_str!("style.css"))); // the app's own rules
let play = beonux_look::button::round("media-playback-start-symbolic", "Play");
beonux_look::button::lay_over(&play); // on a dark plate, for a place over a film
```

A window with the class `beonux` gets our colours and type and follows the desktop between light and dark. Text reaches 7 to 1 on every ground, and a button with a plate reaches it over any picture. A round button is 44 by 44 points and tells its name to a screen reader. `menu::of` puts the menu of an app behind the Beonux symbol. `cargo run -p beonux-look --example show` shows them all.

## Checks

`make check` runs the lint and the tests. `core/tests/lock.rs` tries every row of its table twice: free, where it must work, and locked in. `core/tests/handover.rs` hands 300 pieces and a jump from a locked process to a window, and sends rubbish. `core/tests/card.rs` does the same with buffers from `/dev/udmabuf`, and says so when your computer does not let you use that. With the kernel module `vgem` it also tries a graphics card that never finishes a picture: the window waits as long as it allows, 20 ms in the test, and goes on with the next one. `make fuzz` sends random bytes to the words and the rules of the hand-over, and to the reader of the fields. `cargo bench` measures the hand-over and the lock. `make look` tries the controls in a real GTK on a screen that nobody sees. `make coverage` names each line that no test reaches, in the locked process too.

`make lean` checks [proofs](proofs/CommonProofs/Handover/) about a model of the hand-over, written by hand from the code:

- Each place is with one side at any time, never with both.
- Every piece that the window accepts lies inside the memory, and time never runs backwards among pictures or among sound.
- When the window accepts a picture on the graphics card, it has the buffer open, and light and colour lie inside it.
- After 256 records in a row without a use the film is over, so the window never listens for ever.
- Sound always finds a place, even while the window holds every picture that it can, and a picture finds one, however much sound the window holds.
- The parts of a picture never overlap and always lie inside the piece.

[One](proofs/CommonProofs/Fields/Reader.lean) is about a model of the fields:

- What is read lies inside the bytes, and is no longer than the app allows.
- What was written comes back, whatever follows it.
- A text that is too long is cut at its last whole letter that fits.

And [one](proofs/CommonProofs/Lock/Filter.lean) about a model of the filter for system calls, for any table of refused calls and any number a program can pass:

- Every call gets the answer that is written down for it, and there always is one.
- A call of the table never gets through, and `clone` starts no new process.

The rules for files (Landlock) are kept by Linux and are tested, not proved.

`make anneal` checks the compiled Rust of two decisions with [Anneal](proofs/anneal/):

- For each of the 32 cases, the window takes a piece only when it fits, when the locked process had the place, and when its turn is not over and its time does not go back.
- For all lengths, a text is read only when it lies inside the bytes and is no longer than the app allows.

## The beonux-common ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

## License

[MIT or Apache 2.0](LICENSE), at your choice.
