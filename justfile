[private]
default:
    @just --list

# Build all workspace packages
build:
    cargo build --workspace

# Run the workspace tests
test:
    cargo test --workspace

# Format Rust source files in place
fmt:
    cargo fmt --all

# Check all targets with Clippy and treat warnings as errors
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Check formatting, lint, and run tests without rewriting source files
check: _fmt-check lint test

_fmt-check:
    cargo fmt --all -- --check

# Start the local lab or run a command (status, demo, watch, adverts)
lab action="up":
    @bash lab/run.sh {{quote(action)}}
