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

- **Windows (`x64`, `arm64`)**: Run `pathfinder-<version>-windows-<arch>-setup.exe`.
- **macOS (`arm64`, `x64`)**: Open `pathfinder-<version>-macos-<arch>.dmg` and drag **Pathfinder** into **Applications** (`.tar.gz` also provided).
- **Linux (`x86_64`, `aarch64`)**: Install `pathfinder-<version>-linux-<amd64|arm64>.deb`, run the portable `pathfinder-<version>-linux-<arch>.AppImage`, or extract `.tar.gz` and run `./install.sh`.

Pathfinder uses your system Git installation.

## Development

```bash
git clone https://github.com/bariskisir/pathfinder.git
cd pathfinder
cargo run -p pathfinder-app
```
