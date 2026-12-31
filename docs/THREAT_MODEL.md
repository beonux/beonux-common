<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Threat model (beonux-common)

## What is protected

A person opens a film, a song or a document that somebody sent. The file may be made to take over the program that reads it. Then it must not reach the person's other files, the network or other programs, and must not take over the window.

The border runs between the reading process and the window. [Figure 1 of the architecture](ARCHITECTURE.md) shows it. **After it has read the first byte, the reading process counts as hostile.**

## Threats

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | It reads, writes or removes the person's files | Landlock allows only the named folders and devices | each way tried free and locked in, [lock.rs](../core/tests/lock.rs) |
| T2 | It sends something over the network | The calls are refused | the same test |
| T3 | It starts a program, or types into a terminal | The calls are refused | the same test; `no_new_process` in [Filter.lean](../proofs/CommonProofs/Lock/Filter.lean); `nothing_types_into_a_terminal` in [filter.rs](../core/src/filter.rs) |
| T4 | It uses another numbering of the calls, or a newer call, to get around the filter | Any other numbering is refused, and a call after number 462 is "not there" | `another_set_of_calls_is_no_way_around` in [filter.rs](../core/src/filter.rs); `a_newer_call_never_passes` in [Filter.lean](../proofs/CommonProofs/Lock/Filter.lean) |
| T5 | It uses a file that the window left open | All files are closed that were not named | [lock.rs](../core/tests/lock.rs) |
| T6 | A thread that began before the lock stays free | `lock` fails when there is a second thread | [lock.rs](../core/src/lock.rs) |
| T7 | Wrong numbers make the window read beside the memory | Each number is checked before the memory is touched | `piece_is_right`, `card_is_right` and `points_are_inside` in [Handover](../proofs/CommonProofs/Handover); `rubbish` in [handover.rs](../core/tests/handover.rs) and [card.rs](../core/tests/card.rs) |
| T8 | It floods the window with messages of no use | 256 of them in a row end the hand-over | `no_flood` in [Desk.lean](../proofs/CommonProofs/Handover/Desk.lean) |
| T9 | It changes a piece while the window reads it | The numbers are not in the memory, so the picture is wrong and nothing more | [handover.rs](../core/src/handover.rs) |
| T10 | A picture on the graphics card is never finished | The window waits for a set time and goes on | [card.rs](../core/tests/card.rs), with the kernel module `vgem` |
| T11 | It changes who may read a file, its owner, its times or its notes, by its place or as an open file | The calls are refused, as Landlock does not cover them | [lock.rs](../core/tests/lock.rs) |
| T12 | It reaches another program with a letter, a signal, a shared memory, a queue or a limit | The calls are refused, or allowed only for the process itself | [lock.rs](../core/tests/lock.rs); `no_letters` and `no_signal_to_another` in [Filter.lean](../proofs/CommonProofs/Lock/Filter.lean) |
| T13 | It makes a file unchangeable, or lets other programs wait for it | Only terminals and the graphics chip get orders, and locks and leases are refused | [lock.rs](../core/tests/lock.rs); `no_order_to_a_file_system` in [Filter.lean](../proofs/CommonProofs/Lock/Filter.lean) |
| T14 | It watches a folder to learn the names of files, or reads the notes on a file | The calls are refused | [lock.rs](../core/tests/lock.rs) |
| T15 | A package from outside brings something bad | `core` and `texts` use none; `cargo deny` checks those of `look` | [Cargo.lock](../Cargo.lock), [deny.toml](../deny.toml) |

## On a Mac

macOS closes the reading process in at its start, through the App Sandbox in the signature of the program. The lock checks that this happened and takes two more rights away ([mac.rs](../core/src/lock/mac.rs)). Each way of the table that a Mac has is tried free and locked in ([lock_mac.rs](../core/tests/support/lock_mac.rs)). T4, T6, T10 and T13 speak of Linux alone.

## What is not stopped

- **The processor and the memory.** A locked process may use as much of both as Linux gives it. The app has to end it.
- **The graphics chip.** An app may name it as a device. Then a process that was taken over can keep it busy, and can reach faults in its driver.
- **Linux itself.** A fault in the kernel is a way out.
- **The rules an app gives.** A folder that an app names can be read. The lock cannot tell that it should not have been named.
- **Whether a file is there.** A locked process can ask Linux if a place exists that it can name, and how large and how old the file is. It can tell nobody but the window.
- **How the shared open file is used.** The window and the locked process share one open file, and so its place and its flags. The window must not trust either of them.
- **A device that does more than draw.** Name only the part of the graphics chip that draws (`renderD*`), and never the one that also sets the screen (`card*`).
- **An older Linux.** Landlock 3 came with Linux 6.2. On an older one `lock` fails, and the app opens no file.
- **On a Mac, the parts of the system.** The App Sandbox lets a program read them, and the files of its own app.
- **On a Mac, a wrong signature with one right too many.** The lock tries the network and one folder. It cannot see that a signature opens another folder.
- **The Landlock rules are tested, not proved.** The proofs cover the filter of the calls.

## Reports

A way past the lock or past the checks of the window is a vulnerability. [SECURITY.md](../SECURITY.md) says how to report it in private.
