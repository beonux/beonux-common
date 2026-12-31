<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Plan of beonux-common

As of 30 December 2026, for version 0.0.1. Nothing is released yet. Preview, Video Player and Audio Player use the code from Git, each at a fixed commit.

## Done

| What | Shown by |
| :--- | :--- |
| The lock | [lock.rs](../core/tests/lock.rs), each row free and locked in; [Filter.lean](../proofs/CommonProofs/Lock/Filter.lean) |
| The lock and the hand-over on a Mac | the same tests in the App Sandbox, [lock_mac.rs](../core/tests/support/lock_mac.rs) |
| The hand-over of pictures, sound and bytes | [handover.rs](../core/tests/handover.rs), the [proofs](../proofs/CommonProofs/Handover/), `make fuzz` |
| Pictures that stay on the graphics card | [card.rs](../core/tests/card.rs) |
| Fields | [Reader.lean](../proofs/CommonProofs/Fields/Reader.lean), `make fuzz`, `make anneal` |
| Texts and look | the tests of each crate, `make look` |

## Left

| What | Why it is open |
| :--- | :--- |
| The lock on a Mac with an Intel processor | not tried |
| The lock with a film on graphics chips other than AMD | not tried |
| A limit for memory and processor time | the lock does not have one; the [threat model](THREAT_MODEL.md) says so |

## What the owner decides

- The release. [release.yml](../.github/workflows/release.yml) builds one on trial; a signed tag makes a draft.
- crates.io. `publish = false` stays in Cargo.toml until the whole family is released together. The apps name this code by its commit, and crates.io takes no such crate, so this one goes first.
