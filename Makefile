.DEFAULT_GOAL := help

.PHONY: help build build-release run test fmt fmt-check clippy lint check gen-bank clean

help:
	@echo "Available targets:"
	@echo "  make build         - Compile the project (debug)"
	@echo "  make build-release - Compile optimized binary"
	@echo "  make run           - Run the server (127.0.0.1:8080 by default)"
	@echo "  make test          - Run all tests"
	@echo "  make fmt           - Format code with rustfmt"
	@echo "  make fmt-check     - Check formatting without changing files"
	@echo "  make clippy        - Lint with clippy, warnings as errors"
	@echo "  make lint          - Run fmt-check and clippy"
	@echo "  make check         - Type-check without producing binaries"
	@echo "  make gen-bank      - Regenerate assets/bank.json from the generator"
	@echo "  make clean         - Remove build artifacts"

build:
	cargo build

build-release:
	cargo build --release

run:
	cargo run

test:
	cargo test

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

clippy:
	cargo clippy --all-targets -- -D warnings

lint: fmt-check clippy

check:
	cargo check

gen-bank:
	cargo run --bin gen-bank

clean:
	cargo clean
