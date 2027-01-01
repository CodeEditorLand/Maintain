//! # DeriveEditor::Editor::Project::Contract::GeneratorIdentity::Current: The identity of the running producer.
//!
//! ## Contract
//!
//! - `Method `Current``: The identity of the running producer.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract::GeneratorIdentity`;
//!   the parent module owns the shared contract.

impl ContractGeneratorIdentity {
	/// The identity of the running producer.
	pub fn Current() -> Self {
		Self {
			Build: option_env!("LAND_BUILD_IDENTITY")
				.unwrap_or("unrecorded")
				.to_string(),

			Name: Producer.to_string(),

			Version: env!("CARGO_PKG_VERSION").to_string(),
		}
	}
}

use crate::Editor::Project::Contract::GeneratorIdentity::{
	ContractGeneratorIdentity,
	Producer,
};
