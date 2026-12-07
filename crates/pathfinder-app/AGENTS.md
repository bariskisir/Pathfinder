# pathfinder-app AGENTS.md

- `src/main.rs` is a thin binary entrypoint initializing `tracing-subscriber`, loading settings, and launching the GPUI application.
- `src/lib.rs` enforces `#![deny(clippy::print_stdout, clippy::print_stderr)]`. Use `tracing` for diagnostics and `anyhow::Result` for internal orchestration errors.
- Never run blocking Git or filesystem I/O on the GPUI foreground thread; keep all background tasks cancellable/owned and bounded.
- Preserve Pathfinder's Dark/Light/System palette tokens (`PathFinderPalette`); never hardcode theme colors outside semantic diff/status accents.
- Integration tests aggregate into `tests/all.rs` (`tests/suite/`) and run via `just test-ui`.
