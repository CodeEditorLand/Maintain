//! # DeriveChannel::Channel::Project::Swallow: one channel swallow policy row
//!
//! ## Contract
//!
//! - `ProjectSwallow`: one `(Channel, Kind, Owner)` provider policy row: the
//!   channel or channel prefix the renderer swallows, the provider kind
//!   (`Native` or `Discard`) and the Element or service that serves it.
//! - `MUST` keep all three strings verbatim from the `Route::Swallow` table
//!   (mechanism: plain `String` fields).
//!
//! ## Limits
//!
//! - Does not map the row to a store provider; `DeriveChannel::Provider` owns
//!   that projection.

/// One channel swallow policy row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSwallow {
	/// The channel or channel prefix the renderer swallows.
	pub Channel: String,

	/// The provider kind (`Native` or `Discard`).
	pub Kind: String,

	/// The Element or service that serves the channel.
	pub Owner: String,
}

/// Validates one ProjectSwallow row: Kind is required.
pub fn Validate_ProjectSwallow(Body: &ProjectSwallow) -> Result<(), String> {
	if Body.Kind.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectSwallow: Kind is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectSwallow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectSwallowKind,
	"DeriveChannelProjectSwallow",
	ProjectSwallow,
	Columns = ["Channel", "Kind", "Owner"],
	Validate = Validate_ProjectSwallow
);

/// Canonical Container row for one ProjectSwallow.
pub type ProjectSwallowContainer = Carrier::Row<ProjectSwallowKind>;

impl ProjectSwallow {
	/// Wraps this ProjectSwallow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectSwallowContainer {
		ProjectSwallowContainer::From_Body(
			format!("DeriveChannelProjectSwallow:{}", self.Kind),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
