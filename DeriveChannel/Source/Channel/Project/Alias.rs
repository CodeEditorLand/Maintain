//! # DeriveChannel::Channel::Project::Alias: one channel whose wire prefix differs
//!
//! ## Contract
//!
//! - `ProjectAlias`: one `(Channel, Prefix)` route alias: the channel id the
//!   renderer asks for and the Mountain wire prefix that serves it.
//! - `MUST` keep both strings verbatim from the `Route::Alias` table
//!   (mechanism: plain `String` fields).
//!
//! ## Limits
//!
//! - Does not resolve the prefix to a concrete wire; `ChannelRoute` in Wind
//!   owns that resolution.

/// One channel-to-wire-prefix alias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectAlias {
	/// The channel id the renderer names.
	pub Channel: String,

	/// The Mountain wire prefix that serves the channel.
	pub Prefix: String,
}

/// Validates one ProjectAlias row: Channel is required.
pub fn Validate_ProjectAlias(Body: &ProjectAlias) -> Result<(), String> {
	if Body.Channel.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectAlias: Channel is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectAlias Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectAliasKind,
	"DeriveChannelProjectAlias",
	ProjectAlias,
	Columns = ["Channel", "Prefix"],
	Validate = Validate_ProjectAlias
);

/// Canonical Container row for one ProjectAlias.
pub type ProjectAliasContainer = Carrier::Row<ProjectAliasKind>;

impl ProjectAlias {
	/// Wraps this ProjectAlias row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectAliasContainer {
		ProjectAliasContainer::From_Body(
			format!("DeriveChannelProjectAlias:{}", self.Channel),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
