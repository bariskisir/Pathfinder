# AGENTS.md

Engineering ruleset and architecture contract for contributors and coding agents working in the **Pathfinder** repository.

Treat this document as the single repository contract for every crate. Crate-specific invariants are consolidated in §10; do not add nested `AGENTS.md` files. Rules enforced by the compiler, formatter, linter, tests, or CI are hard gates; rules marked **MUST** are merge blockers, and **SHOULD** rules require a written justification when deviated from.

## 1. Project Overview & Workspace Structure

**Pathfinder** is an open-source, cross-platform desktop Git client built in Rust (edition 2024, pinned in `rust-toolchain.toml`) with GPUI (`gpui-kit`) and system `git` CLI execution.

- `crates/pathfinder-core` — Core settings (`AppSettings` + JSON Schema + `serde_ignored`), semantic themes (`Dark`, `Light`, `System`), 7-language i18n loader (`locales/*.json`), shortcut registry (`ShortcutRegistry`), syntax highlighting, and cross-platform launchers.
- `crates/pathfinder-git` — Bounded, non-blocking `GitRepository` CLI wrapper (`--no-optional-locks` on read-only commands, timeouts, concurrency semaphore, secret redaction), `RepoWatcher`, porcelain v2 status parser, unified/split diff & patch builders, 3-way conflict solver, multi-lane commit graph layout, interactive rebase, Git-Flow, Git-LFS, Subtree, Notes, Sparse Checkout, Rerere, Hooks, Bisect, and Worktrees.
- `crates/pathfinder-updater` — GitHub Releases (`bariskisir/pathfinder`) auto-updater with `SHA256SUMS.txt` verification, bounded downloads/extraction, and atomic binary swap.
- `crates/pathfinder-app` — Desktop GPUI application (`src/actions.rs`, `src/state/`, `src/theme_bridge.rs`, `src/ui/`) and aggregated headless GPUI integration suite (`tests/all.rs`).
- `locales/` — JSON translation catalogs (`en`, `tr`, `de`, `fr`, `zh-CN`, `ja`, `es`).
- `docs/schemas/` — Checked-in `settings.schema.json` generated from `AppSettings` (`just write-config-schema`).
- `build/`, `packaging/`, `.github/workflows/` — Icons, desktop/macOS metadata, and CI/CD workflows.

Workspace boundary discipline:
- **One crate, one bounded responsibility.** Package names use kebab-case with the `pathfinder-` prefix; library targets use `snake_case`.
- Keep `pathfinder-core` deliberately thin and dependency-light (no GPUI or Git CLI dependency). Do not create generic `common`/`misc` dumping grounds.
- Keep test-only fixtures and helpers behind dev-dependencies or `test-support` feature gates so production builds never pull test dependencies.

## 2. Non-Negotiable Baseline

- **MUST NOT** introduce `unsafe` code (`[workspace.lints.rust]` sets `unsafe_code = "forbid"` across the entire workspace).
- **MUST NOT** use `unwrap()` or `expect()` in production code (enforced via workspace Clippy `deny`; unit tests are exempt via `clippy.toml`).
- **MUST NOT** use `println!`/`eprintln!` in libraries (`#![deny(clippy::print_stdout, clippy::print_stderr)]` on crate roots). Use `tracing`.
- **MUST NOT** hold a `MutexGuard`/`RwLockGuard` across `.await`. Copy what you need, drop the guard, then `.await`.
- **MUST NOT** use `#[async_trait]` or `#[allow(async_fn_in_trait)]`. Use native async traits with explicit `Send` bounds where needed.
- **MUST NOT** use sleeps, polling loops, or timeouts to synchronize tests, and **MUST NOT** mutate process environment (`std::env::set_var`/`remove_var`) in tests.
- **MUST NOT** add unpinned git dependencies or dependencies from unknown registries.
- **MUST NOT** grow god modules or god crates.
- **MUST NOT** place test files, inline `#[test]` / `#[cfg(test)]` test code, or `snapshots/` directories under `crates/*/src/`; all tests and snapshots belong strictly under each crate's `tests/` directory.
- **SHOULD NOT** use wildcard `_ =>` match arms on closed enums.
- **SHOULD NOT** add positional `bool` or ambiguous `Option` parameters without typed structs/enums or `/*param_name*/` call-site annotations.
- **SHOULD NOT** use `--all-features` for routine builds and tests.

## 3. Toolchain, Formatting & Dependency Policy

- **Toolchain**: Pin exact stable Rust in `rust-toolchain.toml` (`1.99.1`) with `clippy`, `rustfmt`, and `rust-src`. Use edition 2024 centrally in `[workspace.package]`.
- **Formatting**: `rustfmt.toml` sets `edition = "2024"` and `imports_granularity = "Item"`. Run `just fmt` after edits; `just fmt-check` is a required gate. Never hand-format against rustfmt.
- **Lockfile & Doctests**: Commit `Cargo.lock`. Set `doctest = false` on internal library crates unless doctests are actively maintained.
- **Dependencies**:
  - Declare every dependency version once in `[workspace.dependencies]`; member crates inherit via `{ workspace = true }` and enable features explicitly (`default-features = false` on heavy dependencies).
  - Put OS-specific dependencies under `[target.'cfg(...)'.dependencies]`.
  - Pin any git dependency to an immutable `rev`, never a branch or tag.
  - Prefer a single major version per dependency across the workspace; justify any duplicate.
  - Run `cargo deny check` (`just deny`) for advisories, bans, licenses, and sources, and `cargo shear` (`just shear`) to eliminate unused dependencies.
  - Every advisory exception in `deny.toml` must document the advisory ID, dependency path, why it is unreachable or non-exploitable, removal condition, and review date.

## 4. Module Design, Style & Static Analysis

- **Exports-only `lib.rs`**: Keep `src/lib.rs` as a concise table of contents (`mod` declarations + curated `pub use` re-exports). Business logic belongs in domain-named module files.
- **Visibility**: Default to private; use `pub(crate)` for crate-internal sharing; expose minimal deliberate `pub` APIs via `pub use` rather than leaking whole `pub mod` trees.
- **Module size budget**: Target under **500 LoC** excluding tests; stop and extract a dedicated module along a single functional responsibility boundary before exceeding **~800 LoC**. Move module docs and unit tests with extracted code.
- **Naming & Idioms**:
  - Types: `UpperCamelCase`; functions/modules/variables: `snake_case`; constants/statics: `SCREAMING_SNAKE_CASE`.
  - Inline format arguments (`format!("{value}")`), prefer method references over redundant closures (`items.map(Type::new)`), collapse nested `if` blocks where clear, and avoid single-use helper methods unless naming a real domain concept.
  - Annotate unavoidable positional literals with the exact callee parameter name (`parse_unified_diff(patch, /*compute_word_diff*/ true)`).
- **Lints**:
  - Every crate inherits `[lints] workspace = true`.
  - CI runs Clippy across all targets with `-D warnings`; zero warnings is the baseline.
  - Use `clippy.toml` (`large-error-threshold`, `await-holding-invalid-types`, `disallowed-methods` with reasons) for workspace-wide policy instead of repeating review comments.
  - Never blanket-allow lints; any local `#[allow(...)]` must be narrow and justified with a comment.
- **Documentation**:
  - Start every crate root and non-trivial module with `//!` docs explaining purpose, invariants, and boundaries.
  - Document public items and traits with `///` docs (including error conditions, cancellation, and side effects).
  - Comments explain **why** and invariants, never line-by-line code restatements or changelog notes.

## 5. Error Handling, Concurrency & Observability

- **Errors**:
  - Library crates expose a typed `thiserror` `Error` enum and `pub type Result<T> = std::result::Result<T, Error>;` (do not expose `anyhow::Error` from library APIs).
  - Application orchestration layers may use `anyhow::Result` with `.context(...)`.
  - Keep error messages lowercase and actionable, add context at I/O, parse, network, and subprocess boundaries, and preserve the source chain.
  - Log once at the boundary that can act on the error; never log and re-return the same error at every frame.
  - Validate external inputs at boundaries; use newtypes for invariants rather than raw strings or panics.
- **Async, UI Thread & Resource Bounds**:
  - Never block the GPUI UI thread or async executor. Run all `git` commands, network calls, and filesystem scans asynchronously off the UI thread, bounded by `SystemGitRunner` concurrency permits and subprocess timeouts, and record commands in `OutputLog`.
  - Bound all channels, caches, queues, and concurrent jobs. Give every spawned task a clear ownership/cancellation story (no undocumented detached tasks).
  - Preserve `RepoWatcher` debouncing, 100-commit windowed paging (`log_page`), virtualized lists, and diff line/word guards for large repositories.
- **Logging (`tracing`)**:
  - Use `tracing` exclusively (`#[tracing::instrument(skip_all, ...)]` on function definitions, avoiding duplicate nested spans).
  - Record only safe, bounded structured fields (`%`/`?` sigils). Never log tokens, credentials, passwords, full environment dumps, or sensitive file contents; redact URLs and auth headers at command boundaries.
  - Level discipline: `error` (actionable failure), `warn` (degraded fallback), `info` (lifecycle/state change), `debug` (developer diagnostics), `trace` (high-volume internals).

## 6. Configuration, Schemas & Security

- Model configuration as typed `serde` structs with explicit defaults (`AppSettings`) and diagnose unknown keys via `serde_ignored` instead of silently ignoring typos.
- Keep `docs/schemas/settings.schema.json` synchronized with `AppSettings` (`just write-config-schema`) in the same change that modifies settings; enforce via the schema-drift test.
- Audit external surfaces before landing changes: public Rust APIs, persisted `settings.json` keys and defaults, JSON schema fixtures, and packaging metadata.
- Validate untrusted input at boundaries, pass argument arrays to subprocesses (never shell string interpolation), canonicalize/check paths carefully, and use private temp directories/files to prevent TOCTOU.

## 7. UI, Localization & Interaction Conventions

- Brand spelling is always **`Pathfinder`** (lowercase `f`).
- Drive all colors from semantic `PathFinderPalette` tokens (`Dark`, `Light`, `System` themes); never hardcode ad-hoc colors in widgets.
- Keep rendering deterministic; keep side effects and state mutations out of pure render helpers.
- Keep list rows clean without inline row action buttons; surface item actions via right-click context menus (`ContextMenuTarget`), top menus, and configurable toolbar buttons.
- Render modals inside a deferred occluding backdrop with dedicated focus context (`PathfinderModal`) so background scroll, hover, clicks, and shortcuts cannot leak through.
- Keep vertical scrollbars in a dedicated scrollbar lane so thumbs never overlap content.
- Never perform silent force pushes; `--force-with-lease` requires explicit opt-in (`AppSettings::allow_force_push`, `false` by default) and `ActiveModal::ForcePushConfirm`.
- Keep all user-visible strings in `locales/*.json` (`.t(...)` / `.tf(...)`), with `locales/en.json` as source of truth and exact key + `{placeholder}` parity across all 7 languages. Do not introduce third-party client names or legacy capitalization into locales, docs, packaging metadata, comments, or UI text.

## 8. Testing, Verification & Change Management

- **Runner**: Use `cargo nextest` (`just test`, `just test-ui`), not `cargo test`, for routine runs (`RUST_MIN_STACK=8388608`). Run narrow crate tests per change and the full workspace suite when shared crates (`pathfinder-core`, `pathfinder-git`) change.
- **Organization**:
  - Every crate keeps a `tests/` directory next to `src/`; no crate ships without integration coverage.
  - **MUST** place all tests (unit, integration, headless UI, and `insta` `snapshots/`) under each crate's `tests/` directory (never inside `crates/*/src/`). When a white-box unit test must access crate-private items, attach it via `#[cfg(test)] #[path = ".../tests/..."] mod tests;` pointing into `crates/<crate>/tests/` rather than keeping test files in `src/`.
  - Integration tests aggregate into a single `tests/all.rs` binary per crate to minimize link time, but scenarios are split by public feature area: one directory per subsystem (`tests/settings/`, `tests/github/`, `tests/ui_prefs_push/`) with a `mod.rs` and one focused file per behavior. Never accumulate unrelated scenarios in a single file.
  - Shared fixtures live in `tests/common/mod.rs`; keep them minimal, deterministic, and crate-local. Do not reuse process environment variables to parameterize tests.
- **Assertions & Snapshots**:
  - Use `pretty_assertions::assert_eq` with whole-object comparisons where practical.
  - Use `insta` snapshots for config schemas, formatted outputs, and UI/model state. Review every `.snap.new` diff deliberately before accepting.
  - Do not write tests for statically defined constants or negative tests for deleted behavior.
  - Treat flaky tests as bugs and fix the root cause; support Windows, macOS, and Linux (`#[cfg(...)]` for OS-specific cases).
- **Change Discipline**:
  - Keep changes focused and reviewable (prefer staged changes when exceeding ~500–800 LoC of logic). Avoid drive-by refactors unrelated to the task.
  - Do not re-run the full test suite after a formatter-only pass.
- **Git Safety**: Never run `git commit` or `git push` unless explicitly requested by the user.

### Verification Gates & Definition of Done

```powershell
just fmt-check
just clippy
just clippy-ui
just deny
just shear
just write-config-schema
just test
just test-ui
just build-release
```

A change is complete when:
- It compiles cleanly on the pinned Rust toolchain with zero Clippy warnings (`--all-targets`).
- `just fmt` has been run and `just fmt-check` passes.
- Relevant `nextest` suites pass (full workspace + headless GPUI suite when shared crates or UI change), with new behavior covered by tests/snapshots.
- No `unsafe`, production `unwrap()`/`expect()`, sleeps, env mutations, secret leakage, or test files/snapshots under `src/` were introduced.
- Docs, locales (all 7 languages), and `docs/schemas/settings.schema.json` are up to date with zero drift.
- `just deny` and `just shear` pass cleanly.

## 9. CI/CD Workflows

- [.github/workflows/release.yml](.github/workflows/release.yml) triggers **only on `v*` tag pushes** (plus `workflow_dispatch`) using the pinned `rust-toolchain.toml` and `--locked` builds to publish native packages for Windows, macOS, and Linux along with `SHA256SUMS.txt`.
- [.github/workflows/ci.yml](.github/workflows/ci.yml) is manual-only (`workflow_dispatch`) and enforces `fmt-check`, `clippy`, `clippy-ui`, `cargo deny check`, `cargo shear`, schema drift, and `cargo nextest`.

## 10. Crate-Specific Invariants

The rules above apply workspace-wide. The following crate-local invariants are additionally binding; when a crate rule is stricter than the general rule, the crate rule wins.

### `pathfinder-core`
- `src/lib.rs` stays exports-only (`mod` + curated `pub use`) with `#![deny(clippy::print_stdout, clippy::print_stderr)]`.
- All public fallible APIs return `crate::Result<T>` backed by `crate::Error` (`thiserror`).
- `AppSettings` carries `schema_version`, reports unknown keys via `serde_ignored` without crashing, derives `schemars::JsonSchema`, and stays synchronized with `docs/schemas/settings.schema.json` (`just write-config-schema`).
- Every i18n key referenced from `pathfinder-app/src` exists in `locales/en.json` with exact `{placeholder}` parity across all 7 languages and zero third-party client names.
- Never invoke `cmd.exe /C start` with untrusted file paths or URLs; use the ShellExecute-based launcher helpers.
- Integration suites aggregate through `tests/all.rs`, split by subsystem (`settings/`, `i18n/`, `theme/`, `keymap/`, `syntax/`, `external_tools/`, `platform/`).

### `pathfinder-git`
- `src/lib.rs` stays exports-only with `#![deny(clippy::print_stdout, clippy::print_stderr)]`.
- Expose `Error` (alias `GitError`) and `Result<T>` (alias `GitResult<T>`); wrap external errors (`std::io::Error`, `notify::Error`) instead of leaking third-party error types.
- Always pass `--no-optional-locks` on read-only Git invocations and redact credentials/tokens in URLs and `-c http.extraHeader` before recording to `OutputLog`, `Error::CommandFailed`, or `tracing`.
- Bound concurrent subprocess execution through `SystemGitRunner`'s permit semaphore and enforce timeouts at process boundaries.
- Never synchronize tests with `thread::sleep`; integration suites aggregate through `tests/all.rs` and split scenarios by engine feature (`git_engine_tests/`, `advanced_git_tests/`, `live_remote_tests/`, `force_push/`).

### `pathfinder-updater`
- `src/lib.rs` stays exports-only with private modules and `#![deny(clippy::print_stdout, clippy::print_stderr)]`.
- Expose `Error` (alias `UpdateError`) and `Result<T>` (alias `UpdateResult<T>`) preserving underlying `#[source]` chains.
- Enforce strict 256 MiB bounded reads on every download and archive extraction, reject `.`/`..` path traversal, verify `SHA256SUMS.txt` before installation, and write temporary installers only into private `tempfile` directories.
- Integration suites aggregate through `tests/all.rs`, split by subsystem (`checksum/`, `archive/`, `github/`, `install/`, `platform/`), using deterministic mock HTTP servers rather than sleeps or network access.

### `pathfinder-app`
- `src/main.rs` is a thin binary entrypoint that initializes `tracing-subscriber`, loads settings, and launches the GPUI application.
- `src/lib.rs` enforces `#![deny(clippy::print_stdout, clippy::print_stderr)]`; use `tracing` for diagnostics and `anyhow::Result` for internal orchestration errors.
- Never run blocking Git or filesystem I/O on the GPUI foreground thread; keep every background task cancellable, owned, and bounded.
- Preserve semantic `PathFinderPalette` tokens; never hardcode theme colors outside documented semantic diff/status accents.
- Integration suites aggregate through `tests/all.rs`, split by interaction area (`ui_tests/`, `ui_compare_blame/`, `ui_interaction/`, `ui_prefs_push/`), and run via `just test-ui`.
