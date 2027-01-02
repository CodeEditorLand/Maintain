//! # Registry::Codegen::Ledger_ID: the ledger id owned by a codegen verb
//!
//! ## Contract
//!
//! - `Fn(Verb)`: derives the `Maintain.Codegen.<Name>` ledger id from the
//!   single `GeneratorRegistry::Generator::Generators::Fn()` `Verb` link; empty when no
//!   generator row owns the verb.
//!
//! ## Limits
//!
//! - Reads the authored generator rows only; no second verb/ledger table.

/// Generator ledger id owned by a codegen verb, derived from the single
/// authored `GeneratorRegistry::Generator::Generators::Fn()` `Verb` link; empty when no
/// generator row owns the verb.
pub fn Fn(Verb: &super::Verb::Struct) -> &'static str {
	Generators()
		.iter()
		.find(|Each| {
			Each.Verb == Verb.Name
				&& Each.ID.strip_prefix("Maintain.Codegen.") == Some(Verb.Name)
		})
		.map(|Each| Each.ID)
		.unwrap_or("")
}

use ::GeneratorRegistry::Generator::Generators::Fn as Generators;
