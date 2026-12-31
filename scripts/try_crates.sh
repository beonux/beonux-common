#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Take the crates as a stranger does: by Git, into an empty project that knows nothing of this folder.
#
#     scripts/try_crates.sh          beonux-common and beonux-texts, which need Rust only
#     scripts/try_crates.sh look     beonux-look, which needs GTK
#
# It takes what is committed, not what lies in the folder.
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
commit=$(git -C "$here" rev-parse HEAD)
folder=$(mktemp -d)
trap 'rm -rf "${folder:?}"' EXIT
from="{ git = \"file://$here\", rev = \"$commit\" }"

mkdir "$folder/src"
if [[ ${1:-} == look ]]; then
  crates="beonux-look = $from"
  cat > "$folder/src/main.rs" <<'RUST'
fn main() {
    beonux_look::style::install("");
    println!("a window could open now");
}
RUST
else
  crates="beonux-common = $from
beonux-texts = $from"
  # The first example of the README, and one text in French.
  cat > "$folder/src/main.rs" <<'RUST'
use beonux_common::fields::{Reader, Writer};
use beonux_texts::Language;

fn main() {
    let mut writer = Writer::default();
    writer.add_number(2);
    writer.add_text("Commentary", 200);
    let bytes = writer.bytes();
    let mut reader = Reader::new(&bytes);
    assert_eq!(reader.number(), Some(2));
    assert_eq!(reader.text(200), Some("Commentary"));
    assert!(reader.is_over());
    let french = Language::new("fr_FR.UTF-8", "Open = Ouvrir\n");
    assert_eq!(french.say("Open"), "Ouvrir");
    println!("both crates work");
}
RUST
fi

cat > "$folder/Cargo.toml" <<TOML
[package]
name = "stranger"
version = "0.0.1"
edition = "2024"
rust-version = "1.92"

[dependencies]
$crates
TOML

cd "$folder"
if [[ ${1:-} == look ]]; then
  cargo build --quiet
  echo "crates: beonux-look builds in an empty project"
else
  cargo run --quiet
  echo "crates: beonux-common and beonux-texts work in an empty project"
fi
