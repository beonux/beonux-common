# Instructions for beonux-common

The code that Preview, Video and Music share. Follow `sebastienrousseau/standards` and the rules of beonux-core.

- Work on `feat/v0.0.1`, never on `main`. Run `make check` on Linux, and `make lean` and `make anneal` when a rule of the hand-over or of the filter changes.
- A release is called `beonux-common 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- Run `make look` when `look` changes, and look at `cargo run -p beonux-look --example show` in both themes.
- No package without the owner's approval by name. `core` and `texts` have none, and stay so: the locked process and programs without a window use them. `look` has `gtk4`. `fuzz` has `libfuzzer-sys`, for tests only.
- `unsafe` is in `core/src/lock.rs`, `core/src/handover/memory.rs` and `core/src/handover/passing.rs` only, each block with its reason.
- A new row in "It may not" comes with a try in `core/tests/lock.rs` that works when free and fails when locked.
