//! # GeneratorRegistry::CLI::CLI_Verb::As_Container: wrap one CLI_Verb row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryCLIVerb` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::CLI::CLI_Verb`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this CLI verb row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(format!("CLIVerb/{}", self.Name), *self)
	}
}

use super::Type;
