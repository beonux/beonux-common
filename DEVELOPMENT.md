<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Development (beonux-common)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make check` | Format, lint and tests of `core` and `texts` | Rust; Linux for the lock and the hand-over |
| `make look` | Lint and tests of the controls, on a screen that nobody sees | Linux, GTK 4.16 or later, xvfb |
| `make coverage` | Names each line that no test reaches | Linux, and the llvm-tools of Rust |
| `make seeds` | Replays every kept input through its fuzz target | a C++ compiler |
| `make fuzz` | Sends random bytes to the words and rules of the hand-over and to the fields | cargo-fuzz, nightly Rust |
| `make lean` | Checks the proofs about the rules | the Lean toolchain in `proofs/lean-toolchain` |
| `make anneal` | Checks what is proved about the compiled Rust | cargo-anneal, as in [ci.yml](.github/workflows/ci.yml) |

`cargo bench` measures the hand-over and the lock.

`core` needs Rust 1.85 or later. On a Mac, `cargo test -p beonux-common` runs the tests that need no Linux; CI runs the others on x86 and Arm.

[Architecture](docs/ARCHITECTURE.md) says how the parts fit together, the [threat model](docs/THREAT_MODEL.md) what they protect against, and [AGENTS.md](AGENTS.md) has the rules of the repository.
