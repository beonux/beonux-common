<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# beonux-common · coming from another crate

What each project says about itself, read on crates.io on 31 December 2026:

| Crate | What it is | Licence |
| :--- | :--- | :--- |
| beonux-common | A lock for a process that reads files of strangers, and the way its pictures and sound come back | MIT or Apache 2.0 |
| [landlock](https://crates.io/crates/landlock) | A safe way to use Landlock of Linux | MIT or Apache 2.0 |
| [seccompiler](https://crates.io/crates/seccompiler) | Filters for the calls of a process (seccomp) | Apache 2.0 or BSD |
| [extrasafe](https://crates.io/crates/extrasafe) | Takes rights away from your code | MIT |
| [birdcage](https://crates.io/crates/birdcage) | A sandbox for several systems | GPL 3.0 or later |
| [glycin](https://crates.io/crates/glycin) | Reads pictures in a sandbox | MPL 2.0 or LGPL 2.1 or later |

None was measured against this one.

## Which one

- **You show pictures only, on a GNOME system:** take glycin.
- **You want to choose each rule yourself:** take landlock, and seccompiler for the calls.
- **You play films or sound, or draw pages, and want them back in your window without copies:** that is what this crate is for.

## From landlock or seccompiler

1. Move the code that reads the file into a program of its own. This crate locks a whole process, never a part of your window.
2. Put what you allowed into `Rules`: the open files into `keep`, the folders into `read`, the devices into `devices`. Everything else is closed, so there are no rules for what is forbidden.
3. Replace both calls by `lock(&rules)?`, before the first byte of the file is read.
4. Do not go on after an error. landlock can carry on with less protection on an older Linux. Here `lock` says no below Linux 6.2, and the file must stay closed.

## From glycin

glycin brings its own readers. Here you write the reader and choose what decodes. `handover::Handover` belongs to your window, and `handover::Reader` sends the pictures from the other process. The [architecture](ARCHITECTURE.md) shows the way of one picture.
