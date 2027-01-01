//! # Implementation::Record::State::Candidate: One hand-authored declaration that could be derived procedurally.
//!
//! ## Contract
//!
//! - `StateCandidate`: One hand-authored declaration that could be derived
//!   procedurally.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// One hand-authored declaration that could be derived procedurally.
#[derive(Clone, Serialize)]
pub struct StateCandidate {
	/// Stable candidate identifier.
	pub ID: String,

	/// The declaration's name.
	pub Declaration: String,

	/// The repository-relative path.
	pub Path: String,

	/// The row count the declaration carries.
	pub Rows: usize,

	/// The data the declaration could be derived from.
	pub DerivedFrom: Vec<String>,

	/// The derivation mechanism.
	pub Candidate: String,

	/// The owning agent or Element.
	pub Owner: String,

	/// The current status.
	pub Status: String,
}

/// Validates one StateCandidate row: ID is required.
pub fn Validate_StateCandidate(Body: &StateCandidate) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from(
			"ImplementationStateCandidate: ID is required",
		));
	}

	Ok(())
}

// Canonical ImplementationStateCandidate Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateCandidateKind,
	"ImplementationStateCandidate",
	StateCandidate,
	Columns = [
		"ID",
		"Declaration",
		"Path",
		"Rows",
		"DerivedFrom",
		"Candidate",
		"Owner",
		"Status"
	],
	Validate = Validate_StateCandidate
);

/// Canonical Container row for one StateCandidate.
pub type StateCandidateContainer = Carrier::Row<StateCandidateKind>;

impl StateCandidate {
	/// Wraps this StateCandidate row as one canonical Container row.
	pub fn As_Container(&self) -> StateCandidateContainer {
		StateCandidateContainer::From_Body(
			format!("ImplementationStateCandidate:{}", self.ID),
			self.clone(),
		)
	}
}

use serde::Serialize;
