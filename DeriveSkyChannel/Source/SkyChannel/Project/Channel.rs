//! # DeriveSkyChannel::SkyChannel::Project::Channel: one channel and its two sides
//!
//! ## Contract
//!
//! - `ProjectChannelRow`: one `sky://` channel, the files whose emit or
//!   resolved helper call names it, and whether Sky has a listener for it.
//! - `MUST` keep the emitter files in scan order and allow a file to appear
//!   once per call site (mechanism: `Vec`).
//!
//! ## Limits
//!
//! - Does not prove an emitter actually runs in the selected entry; a call site
//!   is syntactic evidence only.

/// One `sky://` channel and the sides that use it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectChannelRow {
	/// The `sky://` channel address.
	pub Name: String,

	/// The Mountain or Vine files that emit the channel.
	pub EmittedFrom: Vec<String>,

	/// Whether Sky has a listener for the channel.
	pub ListenedFromSky: bool,

	/// The generated DOM mirror `cel:*` event name, or empty when none.
	pub DomMirror: String,
}

/// Validates one ProjectChannelRow row: Name is required.
pub fn Validate_ProjectChannelRow(
	Body: &ProjectChannelRow,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveSkyChannelProjectChannelRow: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveSkyChannelProjectChannelRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectChannelRowKind,
	"DeriveSkyChannelProjectChannelRow",
	ProjectChannelRow,
	Columns = ["Name", "EmittedFrom", "ListenedFromSky", "DomMirror"],
	Validate = Validate_ProjectChannelRow
);

/// Canonical Container row for one ProjectChannelRow.
pub type ProjectChannelRowContainer = Carrier::Row<ProjectChannelRowKind>;

impl ProjectChannelRow {
	/// Wraps this ProjectChannelRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectChannelRowContainer {
		ProjectChannelRowContainer::From_Body(
			format!("DeriveSkyChannelProjectChannelRow:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
