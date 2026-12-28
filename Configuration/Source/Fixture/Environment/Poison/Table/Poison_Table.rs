//! # Fixture::Environment::Poison::Table::Poison_Table: Run every poison row over a scratch copy and report `(Name, Kind, Passed)`.
//!
//! ## Contract
//!
//! - `Fn`: Run every poison row over a scratch copy and report `(Name, Kind,
//!   Passed)`.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Poison::Table`; the parent module owns
//!   the shared contract.

/// Run every poison row over a scratch copy and report `(Name, Kind, Passed)`.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Vec<(String, String, bool)> {

	if !StorePath.exists() {
		return Vec::new();
	}

	crate::Fixture::Environment::Poison::Table::Poisons::Fn()
		.iter()
		.map(|Each| {
			let Passed = With_Scratch::Fn(StorePath, Each.Name, |Scratch| {
				(Each.Apply)(Scratch, SourceRoot)
			})
			.is_ok();

			(Each.Name.to_string(), Each.Kind.to_string(), Passed)
		})
		.collect()
}

use std::path::Path;

use crate::Fixture::Environment::Scratch::With_Scratch;
