//! # Template::CargoConfig::Project: project the Cargo config onto the root and Element configs
//!
//! ## Contract
//!
//! - `HotOf::Fn(Existing) -> Result<Option<String>, String>`: extract
//!   `[profile.dev.package.<hot>]` tables from an existing config.
//! - `Write::Fn(LandRoot, DryRun) -> Result<bool, String>`: project the shared
//!   Cargo config onto the root and existing Element configs.
//!
//! ## Limits
//!
//! - Does not create `.cargo/config.toml` for Elements that do not already
//!   have one.
//!
//! Schema index: `Project` declares its two leaves.

pub mod HotOf;

pub mod Write;
