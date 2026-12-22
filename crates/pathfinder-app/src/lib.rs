//! Desktop GPUI application library for **Pathfinder**.
//!
//! Exposes top-level GPUI actions, application state orchestration, palette bridging,
//! and desktop UI perspectives/dialogs. The thin `src/main.rs` binary composes these
//! modules and boots the GPUI runtime.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod actions;
pub mod assets;
pub mod state;
mod telemetry;
pub mod theme_bridge;
pub mod ui;
