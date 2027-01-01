//! # Resolve::Resolution: the mechanism a service is resolved by
//!
//! ## Contract
//!
//! - `ResolveResolution`: the mechanism a service is resolved by, as the fact declares it:
//!   `Mechanism`, `Module`, `Key` and `Evidence`.
//!
//! ## Limits
//!
//! - A plain data shape; parsed only, never used in ranking.

/// The mechanism a service is resolved by, as the fact declares it.
#[derive(Debug, Clone, Deserialize)]
pub struct ResolveResolution {

	/// How the container resolves the service.
	pub Mechanism: String,

	/// The module the resolution is declared in; empty when absent.
	#[serde(default)]
	pub Module: String,

	/// The key the resolution is registered under; empty when absent.
	#[serde(default)]
	pub Key: String,

	/// The evidence the producer recorded for the resolution; empty when
	/// absent.
	#[serde(default)]
	pub Evidence: String,
}

/// Validates one resolution mechanism row: Mechanism is required.
pub fn Validate_Resolution(Body: &ResolveResolution) -> Result<(), String> {

	if Body.Mechanism.trim().is_empty() {
		return Err(String::from("resolve resolution: Mechanism is required"));
	}

	Ok(())
}

// Canonical resolve-resolution Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ResolutionKind,

	"ResolveResolution",

	ResolveResolution,

	Columns = ["Mechanism", "Module", "Key", "Evidence"],

	Validate = Validate_Resolution
);

/// Canonical Container row for one resolution mechanism.
pub type ResolutionContainer = Carrier::Row<ResolutionKind>;

impl ResolveResolution {

	/// Wraps this resolution row as one canonical Container row.
	pub fn As_Container(&self) -> ResolutionContainer {
		ResolutionContainer::From_Body(
			format!("ResolveResolution:{}", self.Mechanism),

			self.clone(),
		)
	}
}

use serde::Deserialize;
