//! # Implementation::Record::State::Verification: The static verification record.
//!
//! ## Contract
//!
//! - `StateVerification`: The static verification record.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// The static verification record.
#[derive(Clone, Serialize)]
pub struct StateVerification {
	/// The verification mode.
	pub Mode: String,

	/// The sources re-read and cross-checked.
	pub Checked: Vec<String>,

	/// The static findings.
	pub Findings: Vec<String>,
}

/// Validates one StateVerification row: Mode is required.
pub fn Validate_StateVerification(
	Body: &StateVerification,
) -> Result<(), String> {
	if Body.Mode.trim().is_empty() {
		return Err(String::from(
			"ImplementationStateVerification: Mode is required",
		));
	}

	Ok(())
}

// Canonical ImplementationStateVerification Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateVerificationKind,
	"ImplementationStateVerification",
	StateVerification,
	Columns = ["Mode", "Checked", "Findings"],
	Validate = Validate_StateVerification
);

/// Canonical Container row for one StateVerification.
pub type StateVerificationContainer = Carrier::Row<StateVerificationKind>;

impl StateVerification {
	/// Wraps this StateVerification row as one canonical Container row.
	pub fn As_Container(&self) -> StateVerificationContainer {
		StateVerificationContainer::From_Body(
			format!("ImplementationStateVerification:{}", self.Mode),
			self.clone(),
		)
	}
}

use serde::Serialize;
