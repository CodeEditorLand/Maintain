//! # Gate::Generation::At::Generation_Provenance_Check_At: The generation provenance check at an explicit root: every generated
//!
//! ## Contract
//!
//! - `Fn`: The generation provenance check at an explicit root: every generated
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

/// The generation provenance check at an explicit root: every generated
/// `.rs`/`.ts`/`.md` output outside `Target/` carries the producer banner;
/// section-spliced authored files are skipped.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// The generation provenance check over an explicit ledger view.
pub fn Check(
	LandRoot:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<(), String> {
	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/") || Path.contains("/Target/") {
				continue;
			}

			crate::Provenance::Header::Fn(
				LandRoot,
				Path,
				&Row.Producer,
				&Row.Version,
			)
			.map_err(|Why| format!("{Why} ({})", Row.ID))?;
		}
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
