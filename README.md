<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-common</h1>

<p align="center">
  The code that the Beonux apps share, in Rust. It runs on other Linux desktops too. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-common/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-common/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-common/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-common"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-common?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/19061"><img src="https://img.shields.io/cii/percentage/19061?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=for-the-badge" alt="License: MIT OR Apache-2.0" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.85-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.85 or later" height="28" /></a>
</p>

<p align="center">
  There is no demo: this is code for apps, and has no window of its own.
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-common ecosystem**

- [The beonux-common ecosystem](#the-beonux-common-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-common](#when-not-to-use-beonux-common)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

**In preparation.** Five parts are ready to be tried: the lock, the hand-over, the fields, the texts and the look. They are not on crates.io yet. Name the repository in the `Cargo.toml` of your app:

```toml
[dependencies]
beonux-common = { git = "https://github.com/beonux/beonux-common" }
```

`beonux-texts` and `beonux-look` are crates of their own in the same repository.

---

## Requirements

| Part | Needs |
| :--- | :--- |
| The lock and the hand-over | Linux 6.2 or later on a 64-bit Intel, AMD or Arm processor, or a Mac with an Apple processor, and Rust 1.85 |
| Fields and texts | Rust 1.85 |
| Look | GTK 4.16 or later and Rust 1.92 |

`beonux-common` and `beonux-texts` need no other package.

---

## Quick Start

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

---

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
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | Apps: find and get what does a task. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Lock | A process that reads the file of a stranger gives up all other files, the network and other programs first | Ready to be tried |
| Hand-over | Finished pictures, sound and other bytes go to the window through a shared memory | Ready to be tried |
| Graphics card | The window shows a picture where the decoder left it, without a copy | Ready to be tried, on the computers named under [Benchmarks](#benchmarks) and [Features](#features) |
| Fields | Numbers and texts one after another in bytes | Ready to be tried |
| Texts | An app in English, with a table for French | Ready to be tried |
| Look | Colours, type and buttons for a window, in light and dark | Ready to be tried |

---

## Ecosystem comparison

[Coming from another crate](docs/COMPARISON.md) says when landlock, seccompiler or glycin is the better choice, and how to change. Nobody has measured beonux-common against them. The [architecture](docs/ARCHITECTURE.md) says which parts of Linux it uses directly.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Lock a process | 0.17 ms | Virtual machine on an Apple computer |
| A short read, locked in | 196 ns, instead of 178 ns without the lock | The same |
| Hand over a picture of 3840 x 2160, with one copy on each side | about 3 ms | Ryzen AI 9 HX 370 |
| A film of 3840 x 2160 at 60 pictures per second, on the graphics card | 1.0 ms of processor time per picture in the locked process, 1.9 ms in the window | Ryzen AI 9 HX 370 |

The first three were measured on 29 December 2026. `make bench` measures the hand-over, the lock and the fields on your computer.

---

## Features

### The lock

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

On a Mac the system closes the process in when it starts, if the program is signed with the App Sandbox and no other right. `lock` then tries the network and a folder outside. If one of them is open it says no. Afterwards it gives up two more rights: to start a program, and to write a file.

On a Mac `read` and `devices` change nothing. A picture on the graphics chip cannot be handed over on a Mac.

What GStreamer needs to play a film behind this lock, tried on one AMD computer with GStreamer 1.28.10; other graphics chips were not tried:

| Rule | With the processor | With the graphics chip, in addition |
| :--- | :--- | :--- |
| `read` | `/usr/lib` and a list of plugins made before | `/sys/class`, and the one folder that `/sys/class/drm/renderD128` points to |
| `devices` | none | `/dev/dri/renderD128` |

Limits: a thread of the process may still use all the memory and the processor. An open file that is handed over can be used in full.

### The hand-over

The locked process has no way to the screen or the speakers. It writes finished pictures, sound and other bytes, such as the words under a film, into a memory. It shares this memory with the window, and the window shows and plays them.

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

### Texts

`texts` is a crate of its own, without any package. An app is written in English and brings a table with one text in each line. A text that is not in the table stays English.

```rust,ignore
let language = beonux_texts::Language::chosen("Page {} of {} = Page {} sur {}");
language.say("Page 3 of 12"); // "Page 3 sur 12" for a person who chose French
```

### Look

`look` is the crate for windows. It needs GTK 4.16 or later and Rust 1.92, and the locked process of an app never loads it.

```rust,ignore
app.connect_startup(|_| beonux_look::style::install(include_str!("style.css"))); // the app's own rules
let play = beonux_look::button::round("media-playback-start-symbolic", "Play");
beonux_look::button::lay_over(&play); // on a dark plate, for a place over a film
beonux_look::portal::run(make) // `make` builds the app; in the place of app.run()
```

A window with the class `beonux` gets our colours and type and follows the desktop between light and dark. Text reaches 7 to 1 on every ground, and a button with a plate reaches it over any picture. A round button is 44 by 44 points and tells its name to a screen reader.

`menu::whole` puts the menu of an app behind the Beonux symbol. It ends with the user guide, the window on the app and Quit. `guide::open` shows the manual that the app brings along, without a network.

`portal::run` starts the app. Where the portal of the desktop does not answer, the window comes after a second, and GTK alone would wait without an end. It also comes when the same app is just ending.

The crate also has buttons with words, fields, choices, switches, lines of settings, lists, the sidebar and the tabs: [docs/CONTROLS.md](docs/CONTROLS.md) says which one to take, and how each one looks and behaves. `cargo run -p beonux-look --example show` shows the buttons, and the example `pictures` draws every control into a folder.

---

## Configuration

There are no settings and no files to edit. An app names what its locked process may use in `Rules`: the open files it keeps, the folders it reads and the devices it uses. [The lock](#the-lock) shows how.

---

## Examples

| Example | What it shows |
| :--- | :--- |
| [core/examples/first_line.rs](core/examples/first_line.rs) | A whole small program: a locked process reads a file for its window |
| [look/examples/show.rs](look/examples/show.rs) | The buttons: `cargo run -p beonux-look --example show` |
| [look/examples/pictures.rs](look/examples/pictures.rs) | A picture of every control, light and dark |
| [core/tests/lock.rs](core/tests/lock.rs) | Each thing that a locked process may and may not do |
| [core/tests/handover.rs](core/tests/handover.rs) | A locked process and its window, from the first picture to the end |

[beonux-preview](https://github.com/beonux/beonux-preview) is a whole app that uses the lock and the hand-over.

---

## When not to use beonux-common

- **On an older Linux or on Windows.** The lock needs Linux 6.2 or later, or a Mac. On an older Linux `lock` says no, and the app must not read the file.
- **In a Mac program without a signature.** `lock` says no there, because only the App Sandbox closes a process in.
- **To limit how much a process uses.** A locked process may use as much memory and processor as Linux gives it.
- **Where nothing may change.** This is in preparation, and names can still change.

---

## Development

[DEVELOPMENT.md](DEVELOPMENT.md) lists each command and what it needs.

`make check` runs the lint and the tests:

- `core/tests/lock.rs` tries every row of its table twice: free, where it must work, and locked in.
- `core/tests/handover.rs` hands 300 pieces and a jump from a locked process to a window, and sends rubbish.
- `core/tests/card.rs` does the same with buffers from `/dev/udmabuf`, and says so when your computer does not let you use that.

With the kernel module `vgem` the last one also tries a graphics card that never finishes a picture. The window waits as long as it allows, 20 ms in the test, and goes on with the next one.

| Command | What it does |
| :--- | :--- |
| `make look` | Tries the controls in a real GTK, on a screen that nobody sees |
| `make coverage` | Names each line and region that no test reaches, in the locked process too, and fails if there is one |
| `make fuzz` | Sends random bytes to the words and the rules of the hand-over, and to the reader of the fields |
| `make bench` | Measures the hand-over, the lock and the fields, and fails when one is slower than its limit |
| `make bench-look` | Does the same with the controls |
| `make crates` | Takes the crates by Git into an empty project and builds it |

### What is proved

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
- A call of the table never gets through, nor does one that Linux added after the last one that was looked at.
- `clone` starts no new process, no socket is made that sends letters to any address, no signal goes to another process, and nobody gets an order but terminals and the graphics chip.

The rules for files (Landlock) are kept by Linux and are tested, not proved. So is the App Sandbox on a Mac: no proof covers it.

`make anneal` checks the compiled Rust of two decisions with [Anneal](proofs/anneal/):

- For each of the 32 cases, the window takes a piece only when it fits, when the locked process had the place, and when its turn is not over and its time does not go back.
- For all lengths, a text is read only when it lies inside the bytes and is no longer than the app allows.

---

## Security

The lock and the hand-over exist so that a damaged or hostile file reaches nothing but the process that reads it. The [threat model](docs/THREAT_MODEL.md) names each threat, what stops it, and what is not stopped: a fault in Linux itself, for one.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [User manual](docs/USER-MANUAL.md): how to use the crates in your app
- [Architecture](docs/ARCHITECTURE.md): how the parts fit together
- [Controls](docs/CONTROLS.md): how every button, field and list looks and behaves
- [Threat model](docs/THREAT_MODEL.md): what they protect against, and what not
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [Coming from another crate](docs/COMPARISON.md): which one to choose, and how to change
- [Decisions](docs/adr/README.md): what was decided, and why
- [Plan](docs/IMPLEMENTATION-PLAN.md): what is done and what is left
- [Packaging](docs/PACKAGING.md): what a distribution needs to know
- [Development](DEVELOPMENT.md): the commands
- [Contributing](CONTRIBUTING.md) and [support](SUPPORT.md)
- [Changelog](CHANGELOG.md)

---

## Stability guarantees

This is `0.0.1`, before its first release. Names and rules may change before `1.0.0`, and the [changelog](CHANGELOG.md) says how. An app should name one commit, as Preview does, and move on when it is ready.

---

## License

[MIT or Apache 2.0](LICENSE), at your choice.

This licence does not cover the Beonux symbol, the "b" in `look/src/logo.path`. It is a mark: copyright Sebastien Rousseau, [all rights reserved](LICENSES/LicenseRef-beonux-All-Rights-Reserved.txt). An app that is not a part of Beonux shows a symbol of its own.
