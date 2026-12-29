.PHONY: check test fuzz coverage lean anneal

# The lock works on Linux only. On a Mac this checks the filter alone.
check:
	@python3 scripts/check_names.py
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo test --locked --workspace

test: check

# Random bytes for the words and the rules of the hand-over, and for lists of fields. Needs cargo-fuzz and nightly Rust.
fuzz:
	@for target in words desk fields; do \
		cargo +nightly fuzz run $$target -- -max_total_time=20 -max_len=4000 || exit 1; \
	done

# Needs Linux and the llvm-tools of Rust (rustup component add llvm-tools), or LLVM_BIN.
coverage:
	@bash scripts/coverage.sh

# What is proved about the rules, checked by Lean. No gap and no assumption of our own.
lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

# What is proved about the compiled Rust, checked by Anneal.
anneal:
	@for request in taken holds; do \
		cargo anneal verify --request proofs/anneal/$$request.json || exit 1; \
	done
