//! # Derive::Implementation::Derive::Write: Derive and write the implementation-state ledger.
//!
//! ## Contract
//!
//! - `Fn`: Derive and write the implementation-state ledger.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Derive`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Path::Maintain::LedgerPath::Const as LedgerPath;

use crate::Derive::Implementation::Record::State::Flight::Struct as Flight;

use crate::Derive::Implementation::Record::Document::Ledger::Struct as Ledger;

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Derive and write the implementation-state ledger.
///
/// # Errors
///
/// Returns `Err` when the derivation fails, when the ledger cannot be
/// serialised, or when the output directory or file cannot be written.
pub fn Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<(), String> {
	let Ledger = Fn(LandRoot, InFlight)?;

	let Text = Tabular::Record::JSON::Encode::Tabbed::Fn(&Ledger)
		.map_err(|Why| format!("implementation: cannot serialise: {Why}"))?;

	let Text = Hosted::Line::End::Fn(&Text);

	let At = LandRoot.join(LedgerPath);

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"implementation: cannot create `{}`: {Why}",
				Parent.display()
			)
		})?;
	}

	Eliminate::Stage::Emit::Write(&At, &Text, "Maintain Derive").map(|_| ()).map_err(
		|Why| format!("implementation: cannot write `{}`: {Why}", At.display()),
	)
}
