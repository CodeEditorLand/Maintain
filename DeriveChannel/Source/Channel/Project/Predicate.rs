//! # DeriveChannel::Channel::Project::Predicate: one prefix served by a starts-with match
//!
//! ## Contract
//!
//! - `ProjectPredicateRow`: one prefix string served by a
//!   `starts_with("<prefix>:")` predicate (`DispatchMatch.rs`) rather than a
//!   literal wire row.
//! - `MUST` keep the prefix verbatim from the `Route::Predicate` table
//!   (mechanism: plain `String` field).
//!
//! ## Limits
//!
//! - Does not expand the predicate to the wires it admits; the router's
//!   dispatch arms own that set.

/// One route prefix served by a starts-with predicate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPredicateRow {
	/// The channel prefix the router matches with `starts_with`.
	pub Prefix: String,
}

/// Validates one ProjectPredicateRow row: Prefix is required.
pub fn Validate_ProjectPredicateRow(
	Body: &ProjectPredicateRow,
) -> Result<(), String> {
	if Body.Prefix.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectPredicateRow: Prefix is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectPredicateRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectPredicateRowKind,
	"DeriveChannelProjectPredicateRow",
	ProjectPredicateRow,
	Columns = ["Prefix"],
	Validate = Validate_ProjectPredicateRow
);

/// Canonical Container row for one ProjectPredicateRow.
pub type ProjectPredicateRowContainer = Carrier::Row<ProjectPredicateRowKind>;

impl ProjectPredicateRow {
	/// Wraps this ProjectPredicateRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectPredicateRowContainer {
		ProjectPredicateRowContainer::From_Body(
			format!("DeriveChannelProjectPredicateRow:{}", self.Prefix),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
