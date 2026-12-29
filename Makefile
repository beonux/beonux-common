.PHONY: check test coverage

# The lock works on Linux only. On a Mac this checks the filter alone.
check:
	@cargo fmt --all --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo test --locked --workspace

test: check

# Needs Linux and the llvm-tools of Rust (rustup component add llvm-tools), or LLVM_BIN.
coverage:
	@bash scripts/coverage.sh
