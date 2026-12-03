# AGENTS.md

Guidance for coding agents working in the **Pathfinder** repository.

## 1. Project Overview & Workspace Structure

**Pathfinder** is an open-source, cross-platform desktop Git client built in Rust (edition 2024) with GPUI (`gpui-kit`) and system `git` CLI execution.

- `crates/pathfinder-core` — Core settings (`AppSettings`), themes (`Dark`, `Light`, `System`), 7-language i18n loader (`locales/*.json`), shortcut registry (`ShortcutRegistry`), syntax highlighting, and cross-platform launchers.
- `crates/pathfinder-git` — Non-blocking `GitRepository` CLI wrapper (`--no-optional-locks` on read-only commands), `RepoWatcher`, porcelain v2 status parser, unified/split diff & patch builders, 3-way conflict solver, multi-lane commit graph layout, interactive rebase, Git-Flow, Git-LFS, Subtree, Notes, Sparse Checkout, Rerere, Hooks, Bisect, and Worktrees.
- `crates/pathfinder-updater` — GitHub Releases (`bariskisir/pathfinder`) auto-updater with `SHA256SUMS.txt` verification and atomic binary swap.
- `crates/pathfinder-app` — Desktop GPUI application (`src/actions.rs`, `src/state/`, `src/theme_bridge.rs`, `src/ui/`) and headless GPUI integration suites (`tests/`).
- `locales/` — JSON translation catalogs (`en`, `tr`, `de`, `fr`, `zh-CN`, `ja`, `es`).
- `build/`, `packaging/`, `.github/workflows/` — Icons, desktop/macOS metadata, and tag-triggered CI/CD workflows.

## 2. Coding & Architecture Rules

- **Strict `<= 200`-Line File Limit**: Every `.rs` file in `crates/` (both `src/` and `tests/`) MUST stay `<= 200` physical lines after `cargo fmt --all`. Split modules by single functional responsibility (`mod.rs` + focused submodules) rather than letting files exceed 200 lines.
- **No Blocking I/O on the UI Thread**: Run all `git` commands, clone/fetch/push flows, and filesystem scans asynchronously through `PathFinderApp` task helpers and record every Git command to `OutputLog`.
- **Large-Repository Performance**: Preserve `RepoWatcher` background debouncing, 100-commit windowed paging (`log_page`), perspective unload/reload on view switch, virtualized commit/diff lists, and diff line/word guards.
- **UI & Interaction Conventions**:
  - Brand spelling is always **`Pathfinder`** (lowercase `f`).
  - Keep list rows (Working Tree files, Journal, Stashes, Log Graph, Workflow) clean without inline row action buttons; surface item actions via right-click context menus (`ContextMenuTarget`), menus, and toolbar toggles.
  - Render modals inside a deferred occluding backdrop with dedicated focus context (`PathfinderModal`) so scroll events, hover, clicks, and background workspace shortcuts cannot pass through underneath.
  - Keep vertical scrollbars outside content panels in a dedicated scrollbar column (`Scrollbar::vertical`) so thumbs never overlap text or controls.
  - Keep the main window title invariant across perspectives and special views (`<repo> [<branch>] (<path>) - Pathfinder v<version>`, or `Pathfinder v<version>` when no repository is open).
  - Never perform silent force pushes; `--force-with-lease` requires `AppSettings::allow_force_push` (`false` by default) and explicit user confirmation (`ActiveModal::ForcePushConfirm`).

## 3. Localization & String Hygiene

- Every user-visible string MUST come from `locales/*.json` (`.t(...)` / `.tf(...)`), with `locales/en.json` as source of truth and exact key + `{placeholder}` parity across all 7 languages.
- `crates/pathfinder-core/src/i18n/audit_tests.rs` enforces key existence, translation completeness, placeholder parity, `Pathfinder` casing, and forbidden-string exclusions. Do not introduce third-party client names, editor names, marketing buzzwords, or legacy capitalization into locales, docs, packaging metadata, or UI text.

## 4. Build, Lint & Test Commands (Windows)

On Windows PowerShell 5.1, separate commands with `;` or newlines (not `&&`). If `cmake` is not on the default system `PATH`, prepend the installed CMake `bin` folder before invoking Cargo.

```powershell
# Format & lint
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p pathfinder-app --all-targets --features test-support -- -D warnings

# Unit, Git integration & headless GPUI tests
cargo test --workspace
cargo test -p pathfinder-app --features test-support

# Windows release binary
cargo build --release --package pathfinder-app --target x86_64-pc-windows-msvc
```

- **Live Remote Tests**: Tests gated by `LIVE_TESTS=1` target the dedicated throwaway `testfinder` repository; only run them when explicitly needed and leave remote state clean (`refs/heads/master` only).
- **Git Safety**: Never run `git commit` or `git push` in this repository unless explicitly requested by the user.

## 5. CI/CD Workflows

- [.github/workflows/release.yml](.github/workflows/release.yml) triggers **only on `v*` tag pushes** (plus `workflow_dispatch`) to build and publish native setups for Windows (`x64` and `arm64` NSIS `.exe`), macOS (`arm64` and `x64` `.dmg` + `.tar.gz`), and Linux (`x86_64` and `aarch64` `.deb`, `.AppImage`, and `.tar.gz` with `install.sh`), along with `SHA256SUMS.txt`.
- [.github/workflows/ci.yml](.github/workflows/ci.yml) is manual-only (`workflow_dispatch`); automated tests and lints are run locally rather than on GitHub Actions.
