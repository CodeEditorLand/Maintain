//! # Registry::Drift::Findings: strict drift check over the published redb rows
//!
//! ## Contract
//!
//! - `Fn(Root)`: reads the `DerivedGenerationRegistry` rows from
//!   `Target/Knowledge.redb` and runs `Findings_From::Fn`; missing or empty
//!   rows name the build/provenance command that publishes them.
//!
//! ## Limits
//!
//! - Read-only; never writes the store.

/// Strict drift check over the published `DerivedGenerationRegistry` rows in
/// `Target/Knowledge.redb`; missing rows name the build/provenance command
/// that publishes them. Read-only.
pub fn Fn(Root: &Path) -> Vec<Finding> {
	let mut Findings: Vec<Finding> = Vec::new();

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store_Path.is_file() {
		Push::Fn(
			&mut Findings,
			"LedgerRowsMissing",
			format!(
				"generation registry rows {} are missing; publish them with \
				 `Maintain Build` or `Maintain Provenance`",
				Store_Path.display()
			),
			None,
		);

		return Findings;
	}

	let Rows = match Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
	) {
		Ok(Rows) => Rows,

		Err(Why) => {
			Push::Fn(
				&mut Findings,
				"LedgerRowsMissing",
				format!(
					"generation registry rows {}: {Why}; publish them with \
					 `Maintain Build` or `Maintain Provenance`",
					Store_Path.display()
				),
				None,
			);

			return Findings;
		},
	};

	if Rows.is_empty() {
		Push::Fn(
			&mut Findings,
			"LedgerRowsMissing",
			format!(
				"generation registry rows {} are empty; publish them with \
				 `Maintain Build` or `Maintain Provenance`",
				Store_Path.display()
			),
			None,
		);

		return Findings;
	}

	Findings_From::Fn(&Rows)
}

use std::path::Path;

use Hosted::Derivation::Finding;

use super::{Findings_From, Push};
