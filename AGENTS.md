# Instructions for beonux-common

The code that Preview, Video and Music share. Follow `sebastienrousseau/standards` and the rules of beonux-core.

- Work on `feat/v0.0.1`, never on `main`. Run `make check` on Linux, and `make lean` and `make anneal` when a rule of the hand-over or of the filter changes.
- No package without the owner's approval by name. `core` has none, and stays so. `fuzz` has `libfuzzer-sys`, for tests only.
- `unsafe` is in `core/src/lock.rs`, `core/src/handover/memory.rs` and `core/src/handover/passing.rs` only, each block with its reason.
- A new row in "It may not" comes with a try in `core/tests/lock.rs` that works when free and fails when locked.
