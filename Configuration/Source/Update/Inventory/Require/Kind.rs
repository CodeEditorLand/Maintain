//! # Update::Inventory::Require::Kind: how one package is installed
//!
//! ## Contract
//!
//! - `RequireKindEnum`: how one package is installed: `NPMGlobal`, `Cargo` or
//!   `System`.
//! - `MUST` accept only the three declared kinds; an unknown kind fails to
//!   parse (mechanism: `serde` enum, no catch-all).
//! - `MUST` accept both the lowercase wire name and its PascalCase alias for
//!   each variant (mechanism: `#[serde(rename, alias)]`).
//!
//! ## Limits
//!
//! - Does not choose or run the install command; the command a kind implies is
//!   chosen where it is run.
//! - Does not describe the package itself; `Package::RequirePackage` owns its
//!   name, version and probe.

/// How one package is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum RequireKindEnum {
	/// A global npm package, installed with `pnpm add -g`.
	#[serde(rename = "npm-global", alias = "NPMGlobal")]
	NPMGlobal,

	/// A Rust binary, installed with `cargo install --locked`.
	#[serde(rename = "cargo", alias = "Cargo")]
	Cargo,

	/// A package the platform's own package manager owns.
	#[serde(rename = "system", alias = "System")]
	System,
}

use serde::{Deserialize, Serialize};
