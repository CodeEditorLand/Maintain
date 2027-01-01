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
//! - `Project` writes those artefacts under `.config/land/generated/`, removes
//!   stale generated profile files, and folds
//!   `Template::EnvironmentLayerDescriptor` so the layered `.env.Land*` files,
//!   their `.Sample` fallbacks and the land-config environment inventory and
//!   route aliases are projected from the same command.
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

/// Provenance producer named by the generated profile artifacts.
pub const Generator_ID: &str = "Maintain Template";

/// Domain id recorded for the generated profile artifacts.
pub const Domain_ID: &str = "Maintain.Template.Profiles";

/// Exact regeneration command for the generated profile artifacts.
pub const Regen: &str = "cargo run -q -p Maintain -- Codegen Profiles";

/// Typed provenance identity shared by every generated profile artifact.
pub fn Provenance() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(Generator_ID, "", Domain_ID, Regen)
}

pub mod Project;

pub mod Digest;

pub mod Render;

pub mod Resolve;

pub mod Source;

pub mod Validate;
