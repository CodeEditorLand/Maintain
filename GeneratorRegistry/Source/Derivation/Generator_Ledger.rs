//! # GeneratorRegistry::Derivation::Generator_Ledger: project one generator row into a ledger row
//!
//! ## Contract
//!
//! - `Fn`: finds the `Generators()` row by id and projects its authored ledger
//!   fields, falling back to `Empty::Const` when no row matches.
//!
//! ## Limits
//!
//! - Projection helper of `Derivation::Derivations` and the Maintain registry
//!   coverage projection; one leaf of `GeneratorRegistry::Derivation`.

/// Project the single authored `Generators()` row for `ID` into the ledger
/// shape used by `Derivation::Ledger` for `Section::Generators` rows.
pub fn Fn(ID: &str) -> Ledger_Row {
	match Generators().iter().find(|Each| Each.ID == ID) {
		Some(Generator) => {
			Ledger_Row {
				ID: Generator.ID,

				Domain: Generator.Owner,

				Producer: Generator.Producer,

				Source: Generator.Source,

				Version: Generator.Version,

				Schema: Generator.Schema,

				Certificate: Generator.Certificate,

				Certificate_Policy: Generator.Certificate_Policy,

				Inputs: Generator.Inputs,

				Outputs: Generator.Outputs,

				Regen: Generator.Regen,

				Policy: Generator.Policy,

				Gate: Generator.Gate,

				Renderers: Generator.Renderers,

				Mechanism: Generator.Mechanism,

				Language: Generator.Language,
			}
		},

		None => Empty_Ledger,
	}
}

use crate::Ledger::Ledger_Row::Empty::Const as Empty_Ledger;
use crate::Generator::Generators::Fn as Generators;
use crate::Ledger::Ledger_Row::Struct as Ledger_Row;
