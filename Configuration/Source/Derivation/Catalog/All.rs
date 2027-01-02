//! # Derivation::Catalog::All: every registered domain paired with its behavior
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Entry>`: pairs each `GeneratorRegistry::Derivation::Derivations::Fn()` row with its behavior adapter in registry order; a registry row without behavior still appears with failing fallbacks so `Registry::Drift::Validate::Fn()` reports `MissingBehavior`.
//!
//! ## Limits
//!
//! - Registry rows own the metadata; behavior adapters own the closures.

/// Every registered domain, built from `Registry::Derivations()` and paired
/// with its typed behaviour.
pub fn Fn() -> Vec<Entry> {
	let Behaviors = Behaviors();

	::GeneratorRegistry::Derivation::Derivations::Fn()
		.iter()
		.map(|Row| {
			let Found = Behaviors
				.iter()
				.find(|Each| Each.ID == Row.ID)
				.copied()
				.unwrap_or(Behavior {
					ID: Row.ID,
					Domain_ID: Missing_Domain_ID,
					Version: Missing_Version,
					Run: Missing_Run,
					Emit: Missing_Emit,
					Check: Missing_Check,
				});

			Entry {
				ID: Row.ID,
				Version: Row.Version,
				Description: Row.Description,
				Ledger: Row.Ledger,
				Run: Found.Run,
				Emit: Found.Emit,
				Check: Found.Check,
			}
		})
		.collect()
}

use super::Behavior::List::Fn as Behaviors;

use super::Behavior::Struct::Struct as Behavior;

use super::Entry_Row::Struct as Entry;

use super::Missing::{
	Check::Fn as Missing_Check,
	Domain_ID::Fn as Missing_Domain_ID,
	Emit::Fn as Missing_Emit,
	Run::Fn as Missing_Run,
	Version::Fn as Missing_Version,
};
