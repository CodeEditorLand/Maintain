//! # Intake::Record::Offer: what Maintain derived for a demand
//!
//! ## Contract
//!
//! - `RecordOffer`: what Maintain derived for a demand; immutable once
//!   published.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// What Maintain derived for a demand. Immutable once published.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordOffer {
	/// The protocol schema identity.
	pub Schema: String,

	/// The build identity the offer is scoped to.
	pub Context: Context,

	/// The hash of the `Require` document that produced it.
	pub RequireHash: String,

	/// The demand name.
	pub Demand: String,

	/// The pinned upstream revision.
	pub Revision: String,

	/// The derived projection as JSON.
	pub Projection: Value,
}

/// Validates one RecordOffer row: Schema is required.
pub fn Validate_RecordOffer(Body: &RecordOffer) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from("IntakeRecordOffer: Schema is required"));
	}

	Ok(())
}

// Canonical IntakeRecordOffer Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordOfferKind,
	"IntakeRecordOffer",
	RecordOffer,
	Columns = [
		"Schema",
		"Context",
		"RequireHash",
		"Demand",
		"Revision",
		"Projection"
	],
	Validate = Validate_RecordOffer
);

/// Canonical Container row for one RecordOffer.
pub type RecordOfferContainer = Carrier::Row<RecordOfferKind>;

impl RecordOffer {
	/// Wraps this RecordOffer row as one canonical Container row.
	pub fn As_Container(&self) -> RecordOfferContainer {
		RecordOfferContainer::From_Body(
			format!("IntakeRecordOffer:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Record::Context::RecordContextRow as Context;
