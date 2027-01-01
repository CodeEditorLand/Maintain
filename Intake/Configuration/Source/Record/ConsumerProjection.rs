//! # Intake::Record::ConsumerProjection: a realization selected for one consumer
//!
//! ## Contract
//!
//! - `RecordConsumerProjection`: a realization selected for one downstream
//!   consumer.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// A realization selected for one downstream consumer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordConsumerProjection {
	/// The protocol schema identity.
	pub Schema: String,

	/// The downstream consumer's build identity.
	pub Consumer: Context,

	/// The hash of the consumer's `Require` document.
	pub RequireHash: String,

	/// The producer receipt.
	pub Receipt: String,

	/// The map identity.
	pub Map: String,

	/// The producer's build identity.
	pub Producer: Context,

	/// The pinned upstream revision.
	pub Revision: String,

	/// The demand name.
	pub Demand: String,

	/// The digest of the artifact bytes.
	pub ArtifactHash: String,

	/// The public surface, sorted.
	pub Surface: Vec<String>,

	/// The realization stage.
	pub Stage: String,
}

/// Validates one RecordConsumerProjection row: Schema is required.
pub fn Validate_RecordConsumerProjection(
	Body: &RecordConsumerProjection,
) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"IntakeRecordConsumerProjection: Schema is required",
		));
	}

	Ok(())
}

// Canonical IntakeRecordConsumerProjection Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordConsumerProjectionKind,
	"IntakeRecordConsumerProjection",
	RecordConsumerProjection,
	Columns = [
		"Schema",
		"Consumer",
		"RequireHash",
		"Receipt",
		"Map",
		"Producer",
		"Revision",
		"Demand",
		"ArtifactHash",
		"Surface",
		"Stage"
	],
	Validate = Validate_RecordConsumerProjection
);

/// Canonical Container row for one RecordConsumerProjection.
pub type RecordConsumerProjectionContainer =
	Carrier::Row<RecordConsumerProjectionKind>;

impl RecordConsumerProjection {
	/// Wraps this RecordConsumerProjection row as one canonical Container row.
	pub fn As_Container(&self) -> RecordConsumerProjectionContainer {
		RecordConsumerProjectionContainer::From_Body(
			format!("IntakeRecordConsumerProjection:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Record::Context::RecordContextRow as Context;
