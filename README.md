<p align="center">
  <img src="build/icon.png" alt="Pathfinder logo" width="88">
</p>

<h1 align="center">Pathfinder</h1>

<p align="center">
  Open-source cross-platform Git desktop client built with Rust and GPUI.
</p>

<p align="center">
  <a href="https://github.com/bariskisir/pathfinder/actions/workflows/release.yml"><img src="https://github.com/bariskisir/pathfinder/actions/workflows/release.yml/badge.svg" alt="CI status"></a>
  <a href="https://github.com/bariskisir/pathfinder/releases/latest"><img src="https://img.shields.io/github/v/release/bariskisir/pathfinder" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/status-beta-orange.svg" alt="Status: Beta">
  <a href="https://github.com/bariskisir/pathfinder/releases"><img src="https://img.shields.io/github/downloads/bariskisir/pathfinder/total" alt="Total downloads"></a>
  <a href="https://rustyard.store/apps/pathfinder/"><img src="https://rustyard.store/badge.svg" alt="Listed on Rustyard"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT license"></a>
</p>

<p align="center">
  <img src="images/1.png" alt="Pathfinder Working Tree" width="840">
</p>

<p align="center">
  <img src="images/2.png" alt="Pathfinder Commit Details" width="840">
</p>

<p align="center">
  <img src="images/3.png" alt="Pathfinder Log Graph" width="840">
</p>

---

## Install

Download the latest setup package for your platform from [Releases](https://github.com/bariskisir/pathfinder/releases/latest):

## Development

```bash
git clone https://github.com/bariskisir/pathfinder.git
cd pathfinder
cargo run
```

The application builds as a single binary crate. Install Git and the Rust toolchain in `rust-toolchain.toml`. On Windows, use an MSVC toolchain with the C++ build tools and Windows SDK.

Run `cargo run --locked -- <repository>` to open a local checkout. The first launch without a path starts with an empty repository list. Preferences are saved in `preferences.json` in the application configuration directory. The previous `settings.json` remains untouched.

The top menu defines the default keyboard shortcuts. An open context menu takes priority until it closes. For example, on Windows, `Ctrl+Shift+L` opens File History normally and Blame while the file menu is open.

## Verification

All tests live under `tests/`. The binary includes them only in test builds. Run the local suite with the following command.

```bash
cargo test --locked -- --skip test_live_bitbucket
```

Run `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` before submitting changes. Update the settings schema with `just write-config-schema` when its fields change.
