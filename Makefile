.PHONY: check pages complexity licences look bench bench-look crates test seeds fuzz coverage lean anneal dependencies

# On a Mac the tests sign small apps for this computer alone.
check: seeds pages dependencies
	@python3 scripts/check_names.py
	@python3 -I scripts/check_unsafe.py core/src/lock.rs core/src/lock/mac.rs core/tests/support/lock_mac.rs core/src/handover/memory.rs core/src/handover/passing.rs \
		core/tests/support/buffer.rs core/tests/support/stuck.rs core/tests/handover.rs core/tests/lock.rs
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --locked --all-targets -- -D warnings
	@cargo test --locked
	@[ "$$(uname)" != Linux ] || [ "$$(cargo run -q --locked --example first_line -- LICENSE)" = "$$(head -n 1 LICENSE)" ]

# The links between our own files, one version in all places, and no package more than before.
pages:
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -B -m unittest discover -q -s tests
	@python3 -I scripts/check_versions.py

# How hard each function is to read. Needs rust-code-analysis-cli.
complexity:
	@python3 -I scripts/complexity_check.py

# Every file names its licence.
licences:
	@reuse lint -q

test: check

# The controls of the windows. Needs libgtk-4-dev 4.16 or later, and xvfb for a screen that nobody sees.
look:
	@cargo clippy --locked -p beonux-look --all-targets -- -D warnings
	@cargo test --locked -q -p beonux-look --doc
	@mkdir -p target/schemas && glib-compile-schemas --strict --targetdir=target/schemas look/tests/schemas
	@GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none \
		GSETTINGS_SCHEMA_DIR=$(CURDIR)/target/schemas xvfb-run -a bash scripts/coverage.sh -p beonux-look

# Each crate, taken by Git into an empty project. With LOOK=look the one that needs GTK. It takes the last commit.
crates:
	@bash scripts/try_crates.sh $(LOOK)

# How long each part takes. One that is slower than its limit stops it.
bench:
	@cargo bench --locked -p beonux-common

# The same for the controls, on a screen that nobody sees.
bench-look:
	@GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none \
		xvfb-run -a cargo bench --locked -p beonux-look --bench waiting

# Every kept input once through its fuzz target, with normal Rust and a C++ compiler.
seeds:
	@bash scripts/check_seeds.sh

# Random bytes for the words and the rules of the hand-over, and for lists of fields. Needs cargo-fuzz and nightly Rust.
fuzz:
	@for target in words desk fields; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=20 -max_len=4000 || exit 1; \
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

# Each package from elsewhere has a reason in docs/DEPENDENCIES.md, and the lock files name no more than before.
dependencies:
	@python3 -I scripts/dependency_check.py
