//! # Derive::Relay::Record::Claim: One `(Domain, Pattern, Kind)` row.
//!
//! ## Contract
//!
//! - `RecordClaim`: One `(Domain, Pattern, Kind)` row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// One `(Domain, Pattern, Kind)` row.
#[derive(Clone)]
pub struct RecordClaim {
	/// The owning effect domain.
	pub Domain: String,

	/// The exact, prefix or suffix method pattern.
	pub Pattern: String,

	/// The match kind: `Exact`, `Prefix`, `Suffix` or `Gate`.
	pub Kind: String,
}

/// Validates one RecordClaim row: Kind is required.
pub fn Validate_RecordClaim(Body: &RecordClaim) -> Result<(), String> {
	if Body.Kind.trim().is_empty() {
		return Err(String::from("DeriveRecordClaim: Kind is required"));
	}

	Ok(())
}

// Canonical DeriveRecordClaim Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordClaimKind,
	"DeriveRecordClaim",
	RecordClaim,
	Columns = ["Domain", "Pattern", "Kind"],
	Validate = Validate_RecordClaim
);

/// Canonical Container row for one RecordClaim.
pub type RecordClaimContainer = Carrier::Row<RecordClaimKind>;

impl RecordClaim {
	/// Wraps this RecordClaim row as one canonical Container row.
	pub fn As_Container(&self) -> RecordClaimContainer {
		RecordClaimContainer::From_Body(
			format!("DeriveRecordClaim:{}", self.Kind),
			self.clone(),
		)
	}
}
