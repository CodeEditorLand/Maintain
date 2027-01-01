//! # DeriveEditor::Editor::Lower::Contract::Scope::Known: Whether one name may be read here.
//!
//! ## Contract
//!
//! - `Method `Known``: Whether one name may be read here.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract::Scope`; the parent
//!   module owns the shared contract.

impl ContractScopeRow {
	/// Whether one name may be read here.
	pub fn Known(&self, Name: &str) -> bool {
		self.Parameter.contains_key(Name) || self.Local.contains_key(Name)
	}
}

use crate::Editor::Lower::Contract::Scope::ContractScopeRow;
