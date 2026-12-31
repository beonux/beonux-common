<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0004: On a Mac the signature closes the reader in

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decided by:** the maintainers of this crate, after the owner's decision that Audio Player runs on a Mac in 0.0.1

## Context

Landlock and seccomp exist on Linux alone. A Mac program can close itself in with `sandbox_init`, but Apple has marked that call as deprecated. The App Sandbox is the way that Apple supports. The system applies it when a program starts, and the signature of the program asks for it.

## Decision

The program that reads is an app of its own inside the app, signed with the App Sandbox and no other right. `lock` does not trust the signature: it tries the network and a folder outside, and refuses when one of them is open. Then it gives up the right to start a program and the right to write a file.

## What follows

- A program that somebody built without the signature reads nothing, and says why.
- `read` and `devices` of the rules change nothing on a Mac.
- The tests sign small apps for the computer they run on. They need no certificate.
- A picture on the graphics chip is not handed over on a Mac.
