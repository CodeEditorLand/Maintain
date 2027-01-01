//! # DeriveChannel::Channel::Project::Tier: one route prefix and its tier capability
//!
//! ## Contract
//!
//! - `ProjectTier`: one `(Prefix, Capability)` route tier row: the Mountain
//!   wire prefix and the tier capability (`Tier<Capability>`) that governs its
//!   IPC family.
//! - `MUST` keep both strings verbatim from the `Route::Tier` table (mechanism:
//!   plain `String` fields).
//!
//! ## Limits
//!
//! - Does not resolve the capability to a tier value; `TierOf` in Wind owns
//!   that resolution.

/// One route prefix and its tier capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectTier {
	/// The route prefix the Mountain dispatcher gates on.
	pub Prefix: String,

	/// The tier capability name (`Auth`, `Debug`, ...).
	pub Capability: String,
}

/// Validates one ProjectTier row: Prefix is required.
pub fn Validate_ProjectTier(Body: &ProjectTier) -> Result<(), String> {
	if Body.Prefix.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectTier: Prefix is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectTier Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectTierKind,
	"DeriveChannelProjectTier",
	ProjectTier,
	Columns = ["Prefix", "Capability"],
	Validate = Validate_ProjectTier
);

/// Canonical Container row for one ProjectTier.
pub type ProjectTierContainer = Carrier::Row<ProjectTierKind>;

impl ProjectTier {
	/// Wraps this ProjectTier row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectTierContainer {
		ProjectTierContainer::From_Body(
			format!("DeriveChannelProjectTier:{}", self.Prefix),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
