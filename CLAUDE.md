# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build              # Compile the project
cargo run                # Build and run
cargo test               # Run all tests
cargo test test_name     # Run tests matching a pattern
cargo test -- --nocapture  # Show println output in tests
cargo clippy -- -D warnings  # Lint (warnings as errors)
cargo fmt                # Format code
cargo check              # Fast compilation check (no binary)
```

## Project

`issues-cli` is a Rust CLI tool (edition 2024). The binary entry point is `src/main.rs`. No dependencies have been added yet.

## Architecture Notes

- Organize source by domain under `src/` as the project grows (e.g., `src/commands/`, `src/api/`)
- Use `anyhow` for application-level error handling with `?` propagation
- Unit tests go in `#[cfg(test)]` modules within the same file; integration tests go in `tests/`
