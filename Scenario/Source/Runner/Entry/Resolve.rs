//! # Scenario::Runner::Entry::Resolve: Resolves a built-in identifier or a TOML file path to a definition.
//!
//! ## Contract
//!
//! - `Fn`: Resolves a built-in identifier or a TOML file path to a definition.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Entry`; the parent module owns the shared
//!   contract.

/// Resolves a built-in identifier or a TOML file path to a definition.
pub fn Fn(Scenario: &str) -> Result<Definition, String> {
	if let Some(Text) = Builtin::Text(Scenario) {
		return Schema::Parse(Text);
	}

	let Path = Path::new(Scenario);

	if Path.is_file() {
		return Schema::Parse(&std::fs::read_to_string(Path).map_err(
			|Error| format!("scenario {}: {Error}", Path.display()),
		)?);
	}

	Err(format!(
		"unknown scenario `{Scenario}`; built-in scenarios: {}",
		Builtin::Identifiers().join(", ")
	))
}

use std::path::Path;

use crate::Builtin;
use crate::Model::Definition;
use crate::Schema;
