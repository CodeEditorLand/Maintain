//! # Template::CargoConfig::Project: project the Cargo config onto the workspace root
//!
//! ## Contract
//!
//! - `Write::Fn(LandRoot, DryRun) -> Result<bool, String>`: project the shared
//!   Cargo config onto the workspace root `.cargo/config.toml`.
//!
//! ## Limits
//!
//! - Does not write or create any Element `.cargo/config.toml`: one root
//!   profile owns every dev package table so every cargo invocation resolves
//!   the same unit fingerprints.
//!
//! Schema index: `Project` declares its one leaf.

pub mod Write;
