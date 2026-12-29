.PHONY: check test coverage lean anneal

# The lock works on Linux only. On a Mac this checks the filter alone.
check:
	@cargo fmt --all --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo test --locked --workspace

test: check

# Needs Linux and the llvm-tools of Rust (rustup component add llvm-tools), or LLVM_BIN.
coverage:
	@bash scripts/coverage.sh

# What is proved about the rules, checked by Lean. No gap and no assumption of our own.
lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

# What is proved about the compiled Rust, checked by Anneal.
anneal:
	@cargo anneal verify --request proofs/anneal/taken.json
