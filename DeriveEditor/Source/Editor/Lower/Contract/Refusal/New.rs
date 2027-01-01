//! # DeriveEditor::Editor::Lower::Contract::Refusal::New: Name one refusal.
//!
//! ## Contract
//!
//! - `Method `New``: Name one refusal.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract::Refusal`; the parent
//!   module owns the shared contract.

impl ContractRefusal {
	/// Name one refusal.
	pub fn New(Reason: impl Into<String>) -> Self {
		Self { Reason: Reason.into() }
	}
}

use crate::Editor::Lower::Contract::Refusal::ContractRefusal;
