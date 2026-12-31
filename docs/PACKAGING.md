<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Packaging beonux-common

**There is nothing to install.** These are three libraries for Rust, and each app builds them into its own program. So there is no `make install` and no recipe. A distribution meets this code inside the packages of [Preview](https://github.com/beonux/beonux-preview), [Video Player](https://github.com/beonux/beonux-video) and [Audio Player](https://github.com/beonux/beonux-music).

This page is for those who want to look at it, or build it alone. Nothing is released yet; the addresses below are those that a release will have.

## What a release has

| File | What it is |
| :--- | :--- |
| `beonux-common-VERSION.tar.gz` | The source of all three crates, as Git has it at the tag |
| `beonux-common-VERSION-crates.tar.gz` | Every crate that they need. Unpack it after the source, over it. Then nothing is fetched |
| `beonux-common-VERSION.spdx.json`, `beonux-common-VERSION.cdx.json` | The list of parts, with licences and checksums, as SPDX and as CycloneDX |
| `SHA256SUMS` | The checksums of the files above |

## Check where it comes from

The tag is signed with the owner's key. The keys that count are those of [the owner's account on GitHub](https://github.com/sebastienrousseau.keys).

```sh
git tag -v v0.0.1
sha256sum -c SHA256SUMS
gh attestation verify beonux-common-0.0.1.tar.gz --repo beonux/beonux-common
```

The last line asks GitHub whether our release workflow built the file.

## Licence and needs

`MIT OR Apache-2.0`, both in `LICENSES/`.

| Crate | Oldest Rust | Needs |
| :--- | :--- | :--- |
| `beonux-common` | 1.85, that of Debian Stable | Linux 6.2 or later; no other crate |
| `beonux-texts` | 1.85 | no other crate |
| `beonux-look` | 1.92 | GTK 4.16 or later with its headers, and `gtk4` 0.11.5 |

The oldest Rust goes up only when a release says so in the changelog.

## Take a crate into your own project

```toml
[dependencies]
beonux-common = { git = "https://github.com/beonux/beonux-common", branch = "feat/v0.0.1" }
```

`make crates` does this with an empty project and the last commit, and builds it. CI runs it for all three crates, on Intel, AMD and Arm.

## Build and test without a network

```sh
tar xf beonux-common-0.0.1.tar.gz
tar xf beonux-common-0.0.1-crates.tar.gz
cd beonux-common-0.0.1
cargo test --frozen
```

The tests of the lock need a kernel with Landlock and seccomp. A build system that is itself locked in may refuse them. Then the tests fail, and that is right: an app must not read a file without the lock.
