.PHONY: help build release run clean test

help:
	@echo "Drive Launcher - Build Commands"
	@echo ""
	@echo "  make build    Build debug binary"
	@echo "  make release  Build optimized release binary"
	@echo "  make run      Run with test arguments"
	@echo "  make test     Run tests"
	@echo "  make clean    Remove build artifacts"

build:
	cargo build

release:
	cargo build --release
	@echo ""
	@echo "Binary: target/release/drive-launcher.exe"

run:
	cargo run -- --help

test:
	cargo test

clean:
	cargo clean
