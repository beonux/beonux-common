<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Architecture (beonux-common)

Three Rust crates that the Beonux apps build on. An app that opens a file of a stranger reads it in a second process, which locks itself in first. This repository has the lock, and the way back to the window.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    WIN["<b>Window</b><br/>Shows and checks"]:::control
    LOCK["<b>Lock</b><br/>core/src/lock.rs"]:::security
    READ["<b>Reading process</b><br/>Opens a file of a stranger"]:::ingress
    ROOM["<b>Shared memory</b><br/>A few places for pieces"]:::storage
    DESK["<b>Desk</b><br/>core/src/handover/desk.rs"]:::security
    WIN -->|"starts it with open files"| LOCK
    LOCK -->|"no way back"| READ
    READ -->|"writes a piece"| ROOM
    READ -->|"sends its numbers"| DESK
    DESK -->|"right numbers only"| WIN
    WIN -->|"reads the piece"| ROOM
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How a piece of a file reaches a window. The process that reads the file is locked in before it reads, and the window looks at a piece only after its numbers were checked.

**Legend:** amber is the app, blue is what comes from outside, green is a check, grey is what is kept. An arrow shows who acts on what.

**Terms & units:** Landlock: the part of Linux that lets a process give up files. Seccomp: the part that lets it give up calls to Linux. Piece: a picture, some sound or some bytes. GTK: the toolkit that draws the window. Lean 4: a language in which a proof is checked by a program. Fuzzing: running code on random input. MiB: 1,048,576 bytes.

## The crates

| Crate | What is in it | Runs on |
| :--- | :--- | :--- |
| `core` | The lock, the hand-over, and the reading of fields | Linux and macOS; the rules also elsewhere ([lib.rs](../core/src/lib.rs)) |
| `texts` | The words of a program in the language of the person | anywhere |
| `look` | Buttons, menus, colours and the style of Beonux for GTK, and a start that waits for no silent portal | Linux with GTK |

`core` and `texts` use no package from outside. `look` uses `gtk4` ([Cargo.lock](../Cargo.lock)).

## The data

- **Rules** ([lock.rs](../core/src/lock.rs)): what a locked process may still use: open files, folders to read, and devices. All other open files are closed.
- **Filter** ([filter.rs](../core/src/filter.rs)): the calls to Linux that are refused, as one table for each kind of processor. The program for Linux is made from the table.
- **Handover** ([handover.rs](../core/src/handover.rs)): a shared memory with a few places, and two pairs of sockets. It lives as long as the window shows the file. A piece is not copied.
- **Desk** ([desk.rs](../core/src/handover/desk.rs)): which places are out, which are held, and which turn it is. It is plain data without files or sockets, so tests and proofs can use it alone.
- **Card** ([card.rs](../core/src/handover/card.rs)): a picture that already lies in the graphics card, with its measures.
- **Reader** ([fields.rs](../core/src/fields.rs)): takes numbers and texts from the front of some bytes, and never more than there are.

## How a file is opened

1. The window makes a `Handover` and starts the second process with the open file.
2. The process calls `lock`. If Linux refuses, or if a second thread already runs, `lock` fails and the process must end ([lock.rs](../core/src/lock.rs)).
3. It writes a piece into a free place and sends its numbers. It waits when no place is free, so the window sets the pace.
4. The desk checks each number before the memory is touched. No number is ever read from the memory.
5. A new turn, such as a jump in a film, makes everything sent before it old.

## What the code may not do

- Unsafe Rust is in four files: [lock.rs](../core/src/lock.rs), [mac.rs](../core/src/lock/mac.rs), [memory.rs](../core/src/handover/memory.rs) and [passing.rs](../core/src/handover/passing.rs). They speak with the system.
- Everything that decides something is outside of them, and is proved or fuzzed.

## What checks it

| Check | What it covers | Where |
| :--- | :--- | :--- |
| Tests | Two real processes, one locked in; every line reached | [core/tests](../core/tests), [ci.yml](../.github/workflows/ci.yml) |
| Lean | The filter, the desk, the places, a card's measures, the fields | [proofs/CommonProofs](../proofs/CommonProofs) |
| Anneal | Two rules in the compiled Rust | [proofs/anneal](../proofs/anneal) |
| Fuzzing | The words and rules of the hand-over, and the fields; the kept inputs in every check, random ones by hand, and each night at GitHub from the first release on | [fuzz](../fuzz), [cflite-batch.yml](../.github/workflows/cflite-batch.yml) |
| cargo-deny | Licences and advisories of the packages | [deny.toml](../deny.toml) |

A Lean proof is about the rule as written in Lean. That the Rust code does the same is shown by tests, and for the two rules above by Anneal.
