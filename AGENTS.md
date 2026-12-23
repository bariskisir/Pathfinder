# Pathfinder contributor guide

Pathfinder is a desktop Git client for Windows, macOS, and Linux. It builds as one Rust binary crate using GPUI and GPUI Kit. Keep changes focused on the requested behavior and preserve the user's working tree.

## Start here

- Read the relevant feature, its callers, and its tests before editing. Check `git status --short --branch` for work already in progress.
- Use the toolchain pinned in `rust-toolchain.toml`. Install Git and the platform build tools. Windows builds use MSVC and the Windows SDK.
- Run `cargo run --locked -- <repository>` to open a checkout. Use a disposable repository for operations that change files or history.
- Treat `old/` as a local archive. A clean checkout must build and pass tests without it. Keep it out of Git, builds, packaging, and test fixtures.

## Where changes belong

| Location | Responsibility |
| --- | --- |
| `src/main.rs`, `src/app/` | Command-line entry, startup, native menus, and window creation |
| `src/foundation/` | Settings, platform services, localization, theme values, and shared types |
| `src/git/` | Git commands, parsing, repository operations, and history graphs |
| `src/state/` | Application state, selections, commands, and asynchronous work |
| `src/ui/` | GPUI views, dialogs, menus, toolbars, and reusable widgets |
| `src/review/`, `src/updates/` | Review providers and application updates |
| `tests/` | Unit, integration, snapshot, and headless GPUI tests |

Follow a command from its UI entry point through state to the repository operation. Keep rendering free of Git subprocesses. Share one state method across toolbar, menu, keyboard, and context-menu entry points when they perform the same action. Pass the clicked target explicitly when context matters.

## Code structure

- Keep one crate. Prefer the standard library, existing dependencies, and GPUI Kit components. Explain the need for any new dependency.
- Write English identifiers and code without comments. Use names, types, and short functions to express intent. Keep user-facing text in the locale catalogs.
- Give each file one responsibility. Split Rust files before they exceed 300 lines. Group related files by feature when a directory grows beyond 8–10 files. Avoid directories containing only one file.
- Prefer ordinary Rust modules and narrow visibility. Remove dead code, unused parameters, duplicate logic, and obsolete translations as part of the change.
- Follow the lints in `Cargo.toml` and `clippy.toml`. Propagate recoverable errors with context. Keep unsafe code out of the crate.

## Interaction and appearance

- Preserve pane placement, component order, menu item order, separators, enabled states, double-click actions, and existing shortcuts unless the task changes them.
- Menu labels define shortcuts. The top menu wins conflicts by default. While a context menu is open, its matching commands take priority. Respect text input focus and blocking dialogs. Check `src/ui/chrome/shortcuts.rs` when changing routing.
- Use the system font through `src/theme_bridge.rs`. Keep interface scaling independent of font selection. Preserve the light and dark palettes and follow system appearance changes in system mode.
- Keep Merge and Rebase hidden in both toolbar presets by default. Preserve explicit user choices. Both dialogs share the revision picker and graph rows. Opening, filtering, selecting, or cancelling must leave the repository unchanged.
- Update every supported catalog in `locales/` together. Preserve formatting placeholders and check long labels at different scales.

## Repository and data safety

- Use `GitRepository` and the runner in `src/git/runner/`. Pass arguments separately and distinguish revisions from paths. Keep command output and errors subject to redaction.
- Run blocking Git, filesystem, and network work off the UI thread. Before applying asynchronous results, verify that the repository and request are still current.
- Protect uncommitted work. Test operations that modify branches, the index, or history in temporary repositories. Check HEAD, the index, and working files separately.
- Store credentials through the platform secret store. Keep tokens, private keys, personal checkout paths, and private remote URLs out of source, logs, telemetry, screenshots, and snapshots. Use synthetic examples and temporary paths.
- Persist preferences in `preferences.json`. Leave legacy `settings.json` untouched. Keep defaults, serialization, settings controls, and the checked-in schema consistent.
- After a settings change, run `just write-config-schema` or `cargo run --locked -- --write-config-schema docs/schemas/settings.schema.json`. Review the generated diff and test both missing fields and explicit preferences.

## Verification

Place tests under `tests/`. Cargo test discovery is disabled for this binary. Register new files in the relevant test module and confirm that the test runs. Use `cargo test --locked -- <test_name>` for a focused check.

For UI changes, exercise the real command entry point in a headless GPUI test. Check selection, focus, disabled actions, and cancellation. For visual changes, also inspect the affected views when a desktop is available. Review snapshot differences before accepting them.

Run these checks before handing off code changes.

```sh
cargo fmt --check
cargo clippy --locked --all-targets --no-deps -- -D warnings
cargo test --locked -- --skip test_live_bitbucket
git diff --check
```

Keep `LIVE_TESTS` unset for local verification. Live tests can push, force-push, and delete remote refs. Run them only when explicitly requested against a designated test repository. For dependency changes, also run `cargo deny check` and `cargo shear`.

## Before sharing changes

- Review staged changes and untracked files separately. For an outgoing commit, inspect `git log --oneline @{upstream}..HEAD` and `git diff --stat @{upstream} HEAD`. Quote the upstream expression in shells that interpret braces.
- Check the outgoing content for credentials, machine-specific paths, generated binaries, local settings, and accidental deletions. Redact sensitive values when reporting findings.
- For a version bump, check `Cargo.toml`, the Pathfinder entry in `Cargo.lock`, and `packaging/macos/Info.plist`. Keep historical versions in test fixtures when they exercise upgrade behavior.
- Report what changed, what passed, and what remains unverified. Leave commits, pushes, tags, and releases to the user unless explicitly requested.
