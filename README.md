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

## Prerequisites

Pathfinder requires [Git](https://git-scm.com/) to be installed on your system:

- **Windows:** Install [Git for Windows](https://git-scm.com/downloads/win) or run `winget install --id Git.Git -e --source winget`.
- **macOS:** Run `xcode-select --install` (or install via Homebrew: `brew install git`).
- **Linux:** Install via your package manager — e.g. `sudo apt install git` (Debian/Ubuntu, also installed automatically with the `.deb` package), `sudo dnf install git` (Fedora), or `sudo pacman -S git` (Arch).

## Install

Download the latest setup package for your platform from [Releases](https://github.com/bariskisir/pathfinder/releases/latest):

## Development

```bash
git clone https://github.com/bariskisir/pathfinder.git
cd pathfinder
cargo run
```
