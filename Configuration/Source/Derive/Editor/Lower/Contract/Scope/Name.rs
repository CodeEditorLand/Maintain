//! # Derive::Editor::Lower::Contract::Scope::Name: The projected type one name has, if the scope knows it.
//!
//! ## Contract
//!
//! - `Method `Name``: The projected type one name has, if the scope knows it.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Contract::Scope`; the parent module
//!   owns the shared contract.

impl Struct {

	/// The projected type one name has, if the scope knows it.
	pub(crate) fn Name(&self, Name:&str) -> Option<String> {
		self.Local.get(Name).or_else(|| self.Parameter.get(Name)).cloned()
	}
}

use crate::Derive::Editor::Lower::Contract::Scope::Struct;
