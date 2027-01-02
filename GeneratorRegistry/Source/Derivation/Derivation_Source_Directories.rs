//! # GeneratorRegistry::Derivation::Derivation_Source_Directories: unique derivation source directories
//!
//! ## Contract
//!
//! - `Fn`: unique derivation source directories.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Derivation`; the parent owns the shared contract.

/// The canonical source directories of every registered derivation and other
/// artifact, derived from the ledger `Source` parent directory in committed
/// order.
pub fn Fn() -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	for Source in Derivations()
		.iter()
		.map(|Row| Row.Ledger.Source)
		.chain(Other_Artifacts().iter().map(|Row| Row.Ledger.Source))
	{
		let Directory = match Source.rsplit_once('/') {
			Some((Parent, _)) => Parent,

			None => Source,
		};

		if !Directory.is_empty() && !Out.contains(&Directory) {
			Out.push(Directory);
		}
	}

	Out
}

use crate::Derivation::Derivations::Fn as Derivations;
use crate::Artifact::Other_Artifacts::Fn as Other_Artifacts;
