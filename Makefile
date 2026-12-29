.PHONY: all test clean FORCE

all: SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion
	python3 benchmarks/scripts/rust_build_manifest.py

SOAPdenovo-63mer: FORCE
	RUSTC_BOOTSTRAP=1 cargo build --release --manifest-path rust/standard63/Cargo.toml --bin main
	cp rust/standard63/target/release/main $@

SOAPdenovo-127mer: FORCE
	RUSTC_BOOTSTRAP=1 cargo build --release --manifest-path rust/standard127/Cargo.toml --bin main
	cp rust/standard127/target/release/main $@

SOAPdenovo-fusion: FORCE
	RUSTC_BOOTSTRAP=1 cargo build --release --manifest-path rust/fusion/Cargo.toml
	cp rust/fusion/target/release/main $@

test: all
	cargo test --release --manifest-path rust/sparse/Cargo.toml
	cargo test --release --manifest-path rust/sparse/Cargo.toml --features mer127
	RUSTC_BOOTSTRAP=1 cargo test --release --manifest-path rust/standard63/Cargo.toml --bin hash_probe

clean:
	cargo clean --manifest-path rust/standard63/Cargo.toml
	cargo clean --manifest-path rust/standard127/Cargo.toml
	cargo clean --manifest-path rust/fusion/Cargo.toml
	cargo clean --manifest-path rust/sparse/Cargo.toml
	rm -f SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion SOAPdenovo-rust-63mer SOAPdenovo-rust-127mer SOAPdenovo-rust-fusion

FORCE:
