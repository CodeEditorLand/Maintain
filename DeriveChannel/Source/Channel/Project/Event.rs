//! # DeriveChannel::Channel::Project::Event: one event and its wire name
//!
//! ## Contract
//!
//! - `ProjectEventRow`: one event variant and the exact wire string it is
//!   transported as.
//! - `MUST NOT` interpret `Wire` as a pattern: it is the exact wire name
//!   (mechanism: exact `String` equality at consumers).
//!
//! ## Limits
//!
//! - Does not validate that `Wire` is a pattern-free literal or that `Variant`
//!   keeps the source spelling; both are plain `String` fields.

/// One event variant and its wire string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectEventRow {
	/// The variant identifier, as the table spells it.
	pub Variant: String,

	/// The wire string the variant is transported as.
	pub Wire: String,
}

/// Validates one ProjectEventRow row: Variant is required.
pub fn Validate_ProjectEventRow(Body: &ProjectEventRow) -> Result<(), String> {
	if Body.Variant.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectEventRow: Variant is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectEventRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectEventRowKind,
	"DeriveChannelProjectEventRow",
	ProjectEventRow,
	Columns = ["Variant", "Wire"],
	Validate = Validate_ProjectEventRow
);

/// Canonical Container row for one ProjectEventRow.
pub type ProjectEventRowContainer = Carrier::Row<ProjectEventRowKind>;

impl ProjectEventRow {
	/// Wraps this ProjectEventRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectEventRowContainer {
		ProjectEventRowContainer::From_Body(
			format!("DeriveChannelProjectEventRow:{}", self.Variant),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
