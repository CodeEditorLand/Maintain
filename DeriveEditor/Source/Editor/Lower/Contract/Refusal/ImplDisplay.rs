//! # DeriveEditor::Editor::Lower::Contract::Refusal::ImplDisplay: `std::fmt::Display for Refusal` implementation
//!
//! ## Contract
//!
//! - `impl `std::fmt::Display for Refusal``: `std::fmt::Display for Refusal`
//!   implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract::Refusal`; the parent module
//!   owns the shared contract.

impl std::fmt::Display for ContractRefusal {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}", self.Reason)
	}
}

use crate::Editor::Lower::Contract::Refusal::ContractRefusal;
