<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Development (beonux-common)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make check` | Format, lint and tests of `core` and `texts` | Rust, on Linux or a Mac |
| `make test` | The same as `make check` | as `make check` |
| `make dependencies` | Fails when a package from other people comes in, or has no reason in `docs/DEPENDENCIES.md`; part of `make check` | Python 3 |
| `make pages` | Follows the links between our own files, and holds the version and the number of packages; part of `make check` | Python 3 |
| `make licences` | Every file names its licence | reuse |
| `cargo deny --all-features check` | Known faults, licences and sources of the packages; CI runs it | cargo-deny |
| `cargo +1.85.1 build --locked -p beonux-common -p beonux-texts` | Builds `core` and `texts` with the oldest Rust that they promise; CI runs it | Rust 1.85.1, by rustup |
| `make complexity` | Measures how hard each function is to read, and stops at a new one over a limit | rust-code-analysis-cli 0.0.25 |
| `make look` | Lint and tests of the controls, on a screen that nobody sees | Linux, GTK 4.16 or later, xvfb |
| `make coverage` | Names each line and region that no test reaches, and fails if there is one | Linux, and the llvm-tools of Rust |
| `make crates` | Takes the last commit by Git into an empty project, as a stranger would, and builds it. `LOOK=look` does it with the controls | Linux, and GTK for the controls |
| `make bench` | Measures the hand-over, the lock and the fields, and fails when one is slower than its limit | Linux |
| `make bench-look` | The same for the controls | as `make look` |
| `make seeds` | Replays every kept input through its fuzz target | a C++ compiler |
| `make fuzz` | Sends random bytes to the words and rules of the hand-over and to the fields | cargo-fuzz, nightly Rust |
| `make lean` | Checks the proofs about the rules | the Lean toolchain in `proofs/lean-toolchain` |
| `make anneal` | Checks what is proved about the compiled Rust | cargo-anneal, as in [ci.yml](.github/workflows/ci.yml) |

`pre-commit install --hook-type pre-commit --hook-type pre-push` runs `make pages` before each commit and `make check` before each push. An editor that knows containers opens `.devcontainer`, which has all that these commands need except Lean, Anneal and the fuzzer.

`scripts/release.sh beonux-common source` writes the archives of a release into `dist/` and sends nothing. The workflow Release does the same when it is started by hand; only a signed tag makes a draft.

`core` needs Rust 1.85 or later. On a Mac, `cargo test -p beonux-common` tries the lock and the hand-over too: it makes small apps in the temporary folder and signs them for this computer alone. CI runs the tests on Linux with x86 and Arm, and on a Mac.

## Why 100 percent

The locked process reads what a stranger made, and three apps rest on this code. So the limit of `make coverage` is every line and every region, and not a number below it. With 95 percent, somebody would have to decide with each change which lines may stay out. Those would be the ones for a broken file or a full disk.

A line that no test can reach is written in another way or taken out. The number says only that each line ran. Whether the answer was right is for the tests themselves, the fuzzer and the proofs.

[Architecture](docs/ARCHITECTURE.md) says how the parts fit together, the [threat model](docs/THREAT_MODEL.md) what they protect against, the [plan](docs/IMPLEMENTATION-PLAN.md) what is left, and [AGENTS.md](AGENTS.md) has the rules of the repository.
