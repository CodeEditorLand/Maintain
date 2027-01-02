//! # Registry::Drift::Findings_From: strict drift check over published rows
//!
//! ## Contract
//!
//! - `Fn(Rows)`: every registry generator, derivation and declared artifact row
//!   must exist once with every field equal, no extra row may exist, and the
//!   header and non-row sections must equal the typed registry tables.
//!
//! ## Limits
//!
//! - Read-only over the provided rows; no JSON round-trip.

/// Strict drift check over published `DerivedGenerationRegistry` rows: every
/// registry generator, derivation and declared artifact row must exist once
/// with every field equal, no extra row may exist, and the header and non-row
/// sections must equal the typed registry tables. Read-only.
pub fn Fn(Rows: &[Store::Derived::Row::DerivedRowType]) -> Vec<Finding> {
	let mut Findings: Vec<Finding> = Vec::new();

	let Ledger = crate::Registry::Projection::From_Rows(Rows);

	if Ledger.Schema != Generation_Schema {
		Push::Fn(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Schema` differs from \
				 Registry::Generation_Schema",
			),
			None,
		);
	}

	if Ledger.Owners != {
		let Eliminated: Vec<crate::Registry::Ledger::Owner::LedgerOwnerRow> =
			Owners()
				.iter()
				.map(|Row| {
					crate::Registry::Ledger::Owner::LedgerOwnerRow {
						Name: Row.Name.to_string(),

						Root: Row.Root.to_string(),

						Provides: Row
							.Provides
							.iter()
							.map(|Each| (*Each).to_string())
							.collect(),
					}
				})
				.collect();

		Eliminated
	} {
		Push::Fn(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Owners` differs from \
				 Registry::Owners()",
			),
			None,
		);
	}

	if Ledger.Findings != {
		let Eliminated: Vec<
			crate::Registry::Ledger::Finding::LedgerFindingRow,
		> = ::GeneratorRegistry::Ledger::Findings::Fn()
			.iter()
			.map(|Row| {
				crate::Registry::Ledger::Finding::LedgerFindingRow {
					ID: Row.ID.to_string(),

					Mode: Row.Mode.to_string(),

					Detail: Row.Detail.to_string(),

					Writers: Row
						.Writers
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),
				}
			})
			.collect();

		Eliminated
	} {
		Push::Fn(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Findings` differs from \
				 Registry::Findings()",
			),
			None,
		);
	}

	if Ledger.Overlaps != {
		let Eliminated: Vec<String> =
			Overlaps().iter().map(|Each| (*Each).to_string()).collect();

		Eliminated
	} {
		Push::Fn(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Overlaps` differs from \
				 Registry::Overlaps()",
			),
			None,
		);
	}

	if Ledger.EmissionExemptions
		!= {
			let Eliminated:Vec<crate::Registry::Ledger::Emission_Exemption::LedgerEmissionExemptionRow> =
			Emission_Exemptions()
				.iter()
				.map(|Row| crate::Registry::Ledger::Emission_Exemption::LedgerEmissionExemptionRow {
					Source:Row.Source.to_string(),

					Pattern:Row.Pattern.Label().to_string(),

					Kind:Row.Kind.Label().to_string(),

					Reason:Row.Reason.to_string(),

					Owner:Row.Owner.to_string(),

					Task:Row.Task.to_string(),
				})
				.collect();

			Eliminated
		} {
		Push::Fn(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `EmissionExemptions` differs from \
				 Registry::Emission_Exemptions()",
			),
			None,
		);
	}

	if Ledger.EmissionBaseline
		!= {
			let Eliminated:Vec<crate::Registry::Ledger::Emission_Baseline::LedgerEmissionBaselineRow> =
			Emission_Baselines()
				.iter()
				.map(|Row| crate::Registry::Ledger::Emission_Baseline::LedgerEmissionBaselineRow {
					Source:Row.Source.to_string(),

					Pattern:Row.Pattern.Label().to_string(),

					Count:Row.Count,
				})
				.collect();

			Eliminated
		} {
		Push::Fn(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `EmissionBaseline` differs from \
				 Registry::Emission_Baselines()",
			),
			None,
		);
	}

	if Ledger.Generators.is_empty() && Ledger.Artifacts.is_empty() {
		Push::Fn(
			&mut Findings,
			"LedgerArtifactsMissing",
			String::from(
				"generation ledger has no Generators or Artifacts rows",
			),
			None,
		);

		return Findings;
	}

	let mut Expected_Generators: Vec<String> = Vec::new();

	for Row in Generators() {
		Expected_Generators.push(Row.ID.to_string());

		let Matches: Vec<&crate::Registry::Ledger::Row::LedgerRowRow> = Ledger
			.Generators
			.iter()
			.filter(|Value| Value.ID == Row.ID)
			.collect();

		match Matches.len() {
			0 => {
				Push::Fn(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Generators has no row for registry generator `{}`",
						Row.ID
					),
					Some(Row.ID),
				)
			},

			1 => Compare_Generator::Fn(&mut Findings, Matches[0], Row, Row.ID),

			Count => {
				Push::Fn(
					&mut Findings,
					"LedgerRowDuplicate",
					format!(
						"generation ledger declares generator `{}` {Count} times; registry requires exactly one row",
						Row.ID
					),
					Some(Row.ID),
				)
			},
		}
	}

	for Value in &Ledger.Generators {
		if !Expected_Generators.iter().any(|Each| Each == &Value.ID) {
			Push::Fn(
				&mut Findings,
				"LedgerRowUnexpected",
				format!(
					"generation ledger Generators row `{}` is not declared in Registry::Generators()",
					Value.ID
				),
				None,
			);
		}
	}

	let mut Expected_Artifacts: Vec<String> = Vec::new();

	for Row in Derivations() {
		if Row.Section == Section::Generators {
			// The ledger row is the single authored `Generators()` row,
			// already checked above; ensure the derivation names one.
			if !Expected_Generators.iter().any(|Each| Each == &Row.ID) {
				Push::Fn(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Generators has no row for catalog domain `{}` (ledger id `{}`)",
						Row.ID, Row.ID
					),
					Some(Row.ID),
				);
			}

			continue;
		}

		Expected_Artifacts.push(Row.Ledger.ID.to_string());

		let Matches: Vec<
			&crate::Registry::Ledger::Artifact::LedgerArtifactRow,
		> = Ledger
			.Artifacts
			.iter()
			.filter(|Value| Value.ID == Row.Ledger.ID)
			.collect();

		match Matches.len() {
			0 => {
				Push::Fn(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Artifacts has no row for catalog domain `{}` (ledger id `{}`)",
						Row.ID, Row.Ledger.ID
					),
					Some(Row.ID),
				)
			},

			1 => {
				Compare_Artifact::Fn(
					&mut Findings,
					Matches[0],
					&Row.Ledger,
					Row.Ledger.ID,
				)
			},

			Count => {
				Push::Fn(
					&mut Findings,
					"LedgerRowDuplicate",
					format!(
						"generation ledger declares `{}` {Count} times; catalog domain `{}` requires exactly one row",
						Row.Ledger.ID, Row.ID
					),
					Some(Row.ID),
				)
			},
		}
	}

	for Each in Other_Artifacts() {
		Expected_Artifacts.push(Each.Ledger.ID.to_string());

		let Matches: Vec<
			&crate::Registry::Ledger::Artifact::LedgerArtifactRow,
		> = Ledger
			.Artifacts
			.iter()
			.filter(|Value| Value.ID == Each.Ledger.ID)
			.collect();

		match Matches.len() {
			0 => {
				Push::Fn(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Artifacts has no row for declared artifact `{}`",
						Each.Ledger.ID
					),
					Some(Each.Ledger.ID),
				)
			},

			1 => {
				Compare_Artifact::Fn(
					&mut Findings,
					Matches[0],
					&Each.Ledger,
					Each.Ledger.ID,
				)
			},

			Count => {
				Push::Fn(
					&mut Findings,
					"LedgerRowDuplicate",
					format!(
						"generation ledger declares `{}` {Count} times; registry requires exactly one row",
						Each.Ledger.ID
					),
					Some(Each.Ledger.ID),
				)
			},
		}
	}

	for Value in &Ledger.Artifacts {
		if !Expected_Artifacts.iter().any(|Each| Each == &Value.ID) {
			Push::Fn(
				&mut Findings,
				"LedgerRowUnexpected",
				format!(
					"generation ledger Artifacts row `{}` is not declared in the registry",
					Value.ID
				),
				None,
			);
		}
	}

	Findings
}

use Hosted::Derivation::Finding;
use ::GeneratorRegistry::Derivation::Derivations::Fn as Derivations;
use ::GeneratorRegistry::Emission::Emission_Baselines::Fn as Emission_Baselines;
use ::GeneratorRegistry::Emission::Emission_Exemptions::Fn as Emission_Exemptions;
use ::GeneratorRegistry::Ledger::Generation::Const as Generation_Schema;
use ::GeneratorRegistry::Generator::Generators::Fn as Generators;
use ::GeneratorRegistry::Artifact::Other_Artifacts::Fn as Other_Artifacts;
use ::GeneratorRegistry::Ledger::Overlaps::Fn as Overlaps;
use ::GeneratorRegistry::Owner::Owners::Fn as Owners;
use ::GeneratorRegistry::Ledger::Section::Enum as Section;

use super::{Compare_Artifact, Compare_Generator, Push};
