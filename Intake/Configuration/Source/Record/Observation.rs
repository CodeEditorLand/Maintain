//! # Intake::Record::Observation: what an Element actually emitted
//!
//! ## Contract
//!
//! - `RecordObservation`: what an Element actually emitted, as observed by an
//!   independent parser.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// What an Element actually emitted, as observed by an independent parser.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordObservation {
	/// The protocol schema identity.
	pub Schema: String,

	/// `Materialized` is the only stage a build script can establish.
	pub Stage: String,

	/// The build identity the observation is scoped to.
	pub Context: Context,

	/// The offer that was realized.
	pub Offer: String,

	/// The generator source identity.
	pub GeneratorSource: String,

	/// The digest of the artifact bytes.
	pub ArtifactHash: String,

	/// The generated artifact bytes.
	pub Artifact: String,

	/// The public surface, sorted. Syntactic only: never a qualification.
	pub Surface: Vec<String>,
}

/// Validates one RecordObservation row: Schema is required.
pub fn Validate_RecordObservation(
	Body: &RecordObservation,
) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"IntakeRecordObservation: Schema is required",
		));
	}

	Ok(())
}

// Canonical IntakeRecordObservation Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordObservationKind,
	"IntakeRecordObservation",
	RecordObservation,
	Columns = [
		"Schema",
		"Stage",
		"Context",
		"Offer",
		"GeneratorSource",
		"ArtifactHash",
		"Artifact",
		"Surface"
	],
	Validate = Validate_RecordObservation
);

/// Canonical Container row for one RecordObservation.
pub type RecordObservationContainer = Carrier::Row<RecordObservationKind>;

impl RecordObservation {
	/// Wraps this RecordObservation row as one canonical Container row.
	pub fn As_Container(&self) -> RecordObservationContainer {
		RecordObservationContainer::From_Body(
			format!("IntakeRecordObservation:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Record::Context::RecordContextRow as Context;
