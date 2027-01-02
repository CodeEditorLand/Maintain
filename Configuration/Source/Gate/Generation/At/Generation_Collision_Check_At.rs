//! # Gate::Generation::At::Generation_Collision_Check_At: the generation collision check at an explicit root: one producer per output path or section; report-mode findings are validated but do not fail
//!
//! ## Contract
//!
//! - `Fn`: the generation collision check at an explicit root: one producer
//!   per output path or section; report-mode findings are validated but do
//!   not fail.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

/// The generation collision check at an explicit root: one producer per output
/// path or section; report-mode findings are validated but do not fail.
pub fn Fn(LandRoot: &Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// The generation collision check over an explicit ledger view.
pub fn Check(
	LandRoot: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<(), String> {
	let _ = LandRoot;

	for Finding in &Ledger.Findings {
		if Finding.ID.is_empty() || Finding.Detail.is_empty() {
			return Err(format!(
				"generation finding `{}` must have an ID and Detail",
				Finding.ID
			));
		}

		if Finding.Mode != "Report" {
			return Err(format!(
				"generation finding `{}` has mode `{}`, expected `Report`",
				Finding.ID, Finding.Mode
			));
		}

		for Writer in &Finding.Writers {
			if !Ledger.Generators.iter().any(|Row| Row.ID == *Writer) {
				return Err(format!(
					"generation finding `{}` names unknown writer `{Writer}`",
					Finding.ID
				));
			}
		}
	}

	let mut Seen: BBTreeMap<&str, &str> = BBTreeMap::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			if let Some(Previous) =
				Seen.insert(Output.as_str(), Row.ID.as_str())
			{
				if !Ledger.Overlaps.iter().any(|Each| Each == Output) {
					return Err(format!(
						"generation output `{Output}` has two producers: \
						 `{Previous}` and `{}`",
						Row.ID
					));
				}
			}
		}
	}

	Ok(())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
