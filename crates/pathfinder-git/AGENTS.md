# pathfinder-git AGENTS.md

- `src/lib.rs` must remain exports-only with `#![deny(clippy::print_stdout, clippy::print_stderr)]`.
- Expose `Error` (alias `GitError`) and `Result<T>` (alias `GitResult<T>`); wrap external errors (`std::io::Error`, `notify::Error`) rather than leaking third-party error types.
- Always pass `--no-optional-locks` on read-only Git invocations and redact credentials/tokens in URLs and `-c http.extraHeader` before recording to `OutputLog`, `Error::CommandFailed`, or `tracing`.
- Bound concurrent subprocess execution via `SystemGitRunner`'s permit semaphore and enforce timeouts at process boundaries.
- Integration tests aggregate into `tests/all.rs` (`tests/suite/`). Never synchronize tests with `thread::sleep`.
