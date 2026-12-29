.PHONY: check test

# The lock works on Linux only. On a Mac this checks the filter alone.
check:
	@cargo fmt --all --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo test --locked --workspace

test: check
