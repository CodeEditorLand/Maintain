//! # Template::Profiles: generated per-route Cargo profiles, pairings and aliases
//!
//! ## Contract
//!
//! - `Source` reads `.config/land/profiles.toml`, the authored route→Cargo
//!   profile pairing table.
//! - `Resolve` computes each route profile's environment from the existing
//!   route table, `.vscode/land-config.json`, and `.env.Land*` sources.
//! - `Render` renders one self-contained Cargo config per route profile, a
//!   pairing manifest, and the Cargo `[alias]` table.
//! - `Project` writes those artefacts under `.config/land/generated/` and
//!   removes stale generated profile files.
//! - `Maintain Codegen Profiles` writes them; `--Check` detects drift.
//! - `Maintain Template --Check` includes the same projection in its check.
//!
//! ## Limits
//!
//! - Selects route gates, `DebugREPL` and `DevLog` as real Cargo features for
//!   the generated aliases and `Maintain Build`; the tier feature mapping
//!   remains environment-driven.
//! - Does not replace `Maintain Build`; the generated aliases compile
//!   `Mountain`, while Tauri packaging and the non-Rust stages stay there.
//! - Does not force `[env]` values over the caller's shell; shell variables win
//!   unless a generated config opts into `force = true`.
//!
//! Schema index: `Profiles` declares `Project`, `Render`, `Resolve`, `Source`.

pub mod Project;

pub mod Render;

pub mod Resolve;

pub mod Source;

pub mod Validate;
