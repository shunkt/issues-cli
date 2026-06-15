# Plan: Issues CLI — Core Issue Lifecycle (MVP)

**Source PRD**: `docs/spec.prd.md`
**Selected Milestone**: Milestone 1 — Full MVP (PRD defines no milestones; this plan covers the whole spec)
**Complexity**: Large

## Summary
`issues-cli` is a local-first issue tracker stored in SQLite, with image/binary attachments kept as files on disk. This plan builds the full vertical slice: a `clap`-based CLI over a repository/service layer that supports creating, listing, showing, and editing issues, status transitions (with the "Done requires a git commit id" rule), comments, and attachments. Issues are append-only — deletion is intentionally unsupported.

## Key Decisions (assumptions — tell me to change any)
| Decision | Default chosen | Why / alternative |
|---|---|---|
| Data location | `./.issues/` in the current dir (override via `ISSUES_CLI_DIR`) | Matches the git-commit-tied, per-repo workflow. Alt: global `~/.local/share/issues-cli/` |
| Issue ID scheme | Sequential integers (`1, 2, 3…`) | Friendly to type in a CLI. Alt: UUIDs |
| SQLite driver | `rusqlite` (bundled SQLite, synchronous) | No async runtime needed for a local CLI; simpler than `sqlx`. |
| Timestamps | RFC3339 `TEXT` via `chrono` (UTC) | Human-readable in the DB, easy to sort. |
| Attachment storage | `./.issues/attachments/<issue_id>/<filename>`; DB stores metadata only | PRD: "objects stored directly in a folder." |
| Status values | `open`, `in_progress`, `done` | `done` requires a non-empty commit id (PRD rule). |

## Patterns to Mirror
| Category | Source | Pattern |
|---|---|---|
| Naming | _none in repo_ (`src/main.rs:1` is hello-world) | Follow ECC Rust rules: `snake_case` fns/modules, `PascalCase` types, organize by domain |
| Errors | _none in repo_ | `anyhow::Result` + `.with_context(...)` at the app/CLI boundary (per `CLAUDE.md`); `thiserror` typed `DomainError`/`StorageError` for invariant violations |
| Data access | _none in repo_ | Repository pattern behind a trait (`rust/patterns.md`): `IssueRepository` trait + `SqliteIssueRepository` impl + in-memory impl for tests |
| Service layer | _none in repo_ | `IssueService` holds `Box<dyn IssueRepository>` + attachment store; enforces business rules (status, no-delete) |
| Status modeling | _none in repo_ | Enum state machine (`rust/patterns.md`), exhaustive matching, illegal states unrepresentable |
| Tests | _none in repo_ | `#[cfg(test)]` unit tests in-file; `tests/` for CLI integration; `rstest` for parameterized cases; in-memory SQLite (`:memory:`) for repo tests |

## Files to Change
| File | Action | Why |
|---|---|---|
| `Cargo.toml` | UPDATE | Add deps: `clap` (derive), `rusqlite` (bundled), `anyhow`, `thiserror`, `chrono`. Dev: `rstest`, `tempfile`, `assert_cmd`, `predicates` |
| `src/main.rs` | UPDATE | Thin entry: parse CLI, resolve data dir, build service, dispatch command, map errors to exit codes |
| `src/cli.rs` | CREATE | `clap` `Parser`/`Subcommand` definitions for all commands |
| `src/config.rs` | CREATE | Resolve data dir (`ISSUES_CLI_DIR` or `./.issues`), ensure dirs exist |
| `src/domain/mod.rs` | CREATE | Re-export domain types |
| `src/domain/issue.rs` | CREATE | `Issue`, `IssueId`, `Status` enum + parse/display, `DomainError` |
| `src/domain/comment.rs` | CREATE | `Comment` model |
| `src/domain/attachment.rs` | CREATE | `Attachment` metadata model |
| `src/storage/mod.rs` | CREATE | `open_db`, migration runner (idempotent `CREATE TABLE IF NOT EXISTS`), `StorageError` |
| `src/storage/repository.rs` | CREATE | `IssueRepository` trait + `SqliteIssueRepository` (parameterized queries only) |
| `src/storage/attachment_store.rs` | CREATE | Copy files into `attachments/<id>/`, return relative paths |
| `src/service.rs` | CREATE | `IssueService`: orchestrates repo + attachment store; enforces status & no-delete rules |
| `src/commands/mod.rs` | CREATE | Dispatch + shared output formatting |
| `src/commands/{new,list,show,edit,status,comment}.rs` | CREATE | One handler per subcommand |
| `tests/cli.rs` | CREATE | End-to-end CLI tests via `assert_cmd` against a `tempfile` data dir |

## Tasks

### Task 1: Project setup & dependencies
- **Action**: Add dependencies to `Cargo.toml`; create `src/config.rs` to resolve/create the data dir; add `.issues/` to `.gitignore`.
- **Mirror**: `rust/security.md` — read location from env (`ISSUES_CLI_DIR`) with a sensible default; fail fast with context if the dir can't be created.
- **Validate**: `cargo build` succeeds; `cargo test config` confirms dir resolution.

### Task 2: Domain models & status state machine
- **Action**: Define `Issue`, `Comment`, `Attachment`, `IssueId` newtype, and `Status` enum. Implement `Status::FromStr`/`Display`. Add a `transition_to(status, commit_id)` that returns `Err(DomainError::CommitIdRequired)` when moving to `done` without a commit id.
- **Mirror**: `rust/patterns.md` newtype + enum state machine; `thiserror` for `DomainError`.
- **Validate**: `cargo test domain` — RED first, then GREEN (TDD).

### Task 3: Storage layer (SQLite + migrations)
- **Action**: `open_db(path)` opens the connection and runs idempotent migrations for `issues`, `comments`, `attachments` tables (FKs, timestamps). Define `IssueRepository` trait; implement `SqliteIssueRepository` with **parameterized** queries for: `create`, `get`, `list(status filter)`, `update`, `add_comment`, `list_comments`, `add_attachment`, `list_attachments`. No `delete`.
- **Mirror**: `rust/patterns.md` repository trait; `rust/security.md` parameterized queries (SQLite `$1`).
- **Validate**: `cargo test storage` using `:memory:` DB — round-trip create/get/list/update.

### Task 4: Attachment file store
- **Action**: `AttachmentStore::save(issue_id, src_path)` copies the file under `attachments/<issue_id>/` and returns the relative path + filename; reject path traversal in the stored filename.
- **Mirror**: `common/coding-style.md` input validation at boundary; `rust/security.md` sanitize filenames.
- **Validate**: `cargo test attachment` with a `tempfile` dir; assert file exists and traversal is rejected.

### Task 5: Service layer (business rules)
- **Action**: `IssueService` wires repo + attachment store. Methods: `create`, `list`, `show` (issue + comments + attachments), `edit` (title/body), `set_status` (delegates to `Status` transition rule), `comment`. Update `updated_at` on every mutation. No `delete` method exists.
- **Mirror**: `rust/patterns.md` service layer with constructor-injected `Box<dyn IssueRepository>`.
- **Validate**: `cargo test service` with the in-memory repo — including the "done without commit id fails" case.

### Task 6: CLI surface & command handlers
- **Action**: Define `clap` subcommands in `cli.rs`: `new`, `list`, `show`, `edit`, `status`, `comment` (matching the flags in the Summary). Implement one handler per command in `src/commands/`. Wire `main.rs` to parse → build service → dispatch → print result / map errors to non-zero exit.
- **Mirror**: `CLAUDE.md` — `anyhow` `?` propagation; `common/coding-style.md` user-friendly error messages.
- **Validate**: `cargo run -- new --title "test"` then `cargo run -- list` shows it.

### Task 7: Integration tests & polish
- **Action**: `tests/cli.rs` drives the binary with `assert_cmd` against a `tempfile` data dir for the core flows (create → comment → attach → mark done with commit id; reject done without commit). Run `fmt` + `clippy`.
- **Mirror**: `rust/testing.md` integration tests in `tests/`.
- **Validate**: full validation block below passes.

## Validation
```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release
# Smoke test:
ISSUES_CLI_DIR="$(mktemp -d)" cargo run -- new --title "First issue" --body "hello"
ISSUES_CLI_DIR="$(mktemp -d)" cargo run -- list
```

## Risks
| Risk | Likelihood | Mitigation |
|---|---|---|
| `rusqlite` bundled-SQLite build needs a C toolchain | Medium | `bundled` feature compiles SQLite from source; document `cc` requirement. Fallback: system SQLite |
| Attachment path traversal / filename collisions | Medium | Sanitize filename, store under per-issue dir, validate at boundary |
| Data-dir choice (`./.issues` vs global) wrong for user's workflow | Medium | Surfaced as a Key Decision — easy to flip before coding |
| Status model grows (e.g. reopen, custom states) | Low | Enum + `transition_to` centralizes rules; cheap to extend |
| No-delete requirement bypassed via DB edits | Low | Out of scope (CLI provides no delete path); document as intentional |

## Acceptance
- [ ] All tasks complete
- [ ] `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` all pass
- [ ] Create / edit / list / show / comment / attach all work via the CLI
- [ ] Marking an issue `done` without a commit id is rejected; with one, it succeeds
- [ ] No delete command exists (append-only enforced)
- [ ] Test coverage ≥ 80% on domain + service + storage logic
- [ ] Patterns mirrored from ECC Rust rules, not reinvented
```