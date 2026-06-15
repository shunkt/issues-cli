# issues-cli

A local-first issue tracker that runs entirely on your machine. Issues are
stored in SQLite and binary attachments (images, logs, etc.) are kept as files
on disk. Issues are **append-only** — there is no delete command.

## Features

- **Create** issues with a title, body, and optional file attachments
- **Edit** an issue's title and body, and add more attachments
- **Status** transitions: `open`, `in_progress`, `done`
  - Marking an issue `done` **requires a git commit id**
- **Comment** on issues
- **List** all issues, optionally filtered by status
- **Show** a single issue with its comments and attachments
- No deletion — the history is preserved by design

## Install

Requires a Rust toolchain (edition 2024). SQLite is bundled and compiled from
source, so a C compiler must be available.

```bash
cargo build --release
# binary at target/release/issues-cli
```

Or run directly during development:

```bash
cargo run -- <command> [args]
```

## Data location

By default, data lives in `./.issues/` in the current directory:

```
.issues/
├── issues.db                 # SQLite database
└── attachments/
    └── <issue_id>/<filename> # stored attachment files
```

Override the location with the `ISSUES_CLI_DIR` environment variable:

```bash
ISSUES_CLI_DIR=~/my-issues issues-cli list
```

## Usage

```bash
# Create an issue (body and attachments are optional; --attach is repeatable)
issues-cli new --title "Fix login bug" --body "Users cannot log in" \
  --attach screenshot.png

# List issues (optionally filter by status)
issues-cli list
issues-cli list --status open

# Show one issue with its comments and attachments
issues-cli show 1

# Edit title and/or body, or add attachments
issues-cli edit 1 --title "Fix login redirect bug"
issues-cli edit 1 --body "Updated repro steps" --attach logs.txt

# Add a comment
issues-cli comment 1 "Reproduced on staging"

# Update status (done requires --commit)
issues-cli status 1 in_progress
issues-cli status 1 done --commit a1b2c3d
```

`issues-cli --help` lists all commands; `issues-cli <command> --help` shows the
options for a specific command.

## Development

```bash
cargo build              # compile
cargo test               # run unit + integration tests
cargo clippy -- -D warnings   # lint (warnings as errors)
cargo fmt                # format
```

### Architecture

Source is organized by domain under `src/`:

| Module | Responsibility |
|---|---|
| `domain/` | Core types: `Issue`, `Status`, `Comment`, `Attachment`, `IssueId`, `DomainError` |
| `storage/` | SQLite connection + migrations, `IssueRepository` trait and SQLite impl, attachment file store |
| `service.rs` | `IssueService` — business rules (status transitions, no delete) |
| `cli.rs` | `clap` command definitions |
| `commands/` | One handler per subcommand |
| `config.rs` | Data-directory resolution |

Tests: unit tests live in `#[cfg(test)]` modules alongside their code;
end-to-end tests in `tests/cli.rs` drive the compiled binary with `assert_cmd`.

## License

Not yet specified.
