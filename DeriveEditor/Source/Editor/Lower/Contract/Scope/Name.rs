//! # DeriveEditor::Editor::Lower::Contract::Scope::Name: The projected type one name has, if the scope knows it.
//!
//! ## Contract
//!
//! - `Method `Name``: The projected type one name has, if the scope knows it.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract::Scope`; the parent
//!   module owns the shared contract.

impl ContractScopeRow {
	/// The projected type one name has, if the scope knows it.
	pub fn Name(&self, Name: &str) -> Option<String> {
		self.Local.get(Name).or_else(|| self.Parameter.get(Name)).cloned()
	}
}

use crate::Editor::Lower::Contract::Scope::ContractScopeRow;
