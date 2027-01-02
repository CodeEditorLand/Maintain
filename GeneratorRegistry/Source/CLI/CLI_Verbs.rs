//! # GeneratorRegistry::CLI::CLI_Verbs: committed CLI verb rows
//!
//! ## Contract
//!
//! - `Fn`: committed CLI verb rows.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::CLI`; the parent owns the shared contract.

/// Registry-backed CLI verbs derived from `Codegen`, `Derivations` and the
/// `Verb` of every derivation row.
pub fn Fn() -> Vec<CLI_Verb> {
	let mut Out: Vec<CLI_Verb> = vec![
		CLI_Verb {
			Name: "Codegen",

			Description: "Run one code generator over the tree",

			Kind: CLI_Kind::Codegen,
		},
		CLI_Verb {
			Name: "Derivations",

			Description: "List, emit or check the registered derivation domains",

			Kind: CLI_Kind::Derivations,
		},
	];

	for Each in Derivations() {
		if Each.Verb.is_empty()
			|| Out.iter().any(|Known| Known.Name == Each.Verb)
		{
			continue;
		}

		Out.push(CLI_Verb {
			Name: Each.Verb,
			Description: Each.Description,
			Kind: CLI_Kind::Domain,
		});
	}

	Out
}

use crate::CLI::CLI_Kind::Enum as CLI_Kind;
use crate::CLI::CLI_Verb::Struct as CLI_Verb;
use crate::Derivation::Derivations::Fn as Derivations;
