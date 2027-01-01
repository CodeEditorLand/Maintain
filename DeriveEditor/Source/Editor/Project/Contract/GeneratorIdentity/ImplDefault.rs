//! # DeriveEditor::Editor::Project::Contract::GeneratorIdentity::ImplDefault: `Default for GeneratorIdentity` implementation
//!
//! ## Contract
//!
//! - `impl `Default for GeneratorIdentity``: `Default for GeneratorIdentity`
//!   implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract::GeneratorIdentity`;
//!   the parent module owns the shared contract.

impl Default for ContractGeneratorIdentity {
	/// A plan that predates this field names no generator, and says so.
	fn default() -> Self {
		Self {
			Build: "unrecorded".to_string(),

			Name: "unrecorded".to_string(),

			Version: "unrecorded".to_string(),
		}
	}
}

use crate::Editor::Project::Contract::GeneratorIdentity::ContractGeneratorIdentity;
