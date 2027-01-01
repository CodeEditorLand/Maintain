//! # VerificationMatrix: typed invariant -> gate -> test -> probe -> evidence -> negative control
//!
//! ## Contract
//!
//! - `Model`: the typed verification matrix schema
//!   (`Land.VerificationMatrix/1`): one row per ownership invariant, contract
//!   invariant or bug-class rule with its structural gates, unit/vitest tests,
//!   packaged probes/scenarios, evidence artifacts and negative controls.
//! - `Rows()`: the one full matrix row set. It is the authored invariant rows
//!   (`::VerificationMatrix::Registry::Rows`) plus one procedurally generated
//!   coverage row per registered `Registry::Validators` row and per registered
//!   `Registry::Derivation_Gates` row, derived from their descriptors
//!   (`Descriptors()`: reference, typed `Kind`, suite and owning `Source`,
//!   registry description, unit/vitest test anchors and negative controls); no
//!   hand-maintained validator/gate coverage list exists, so a newly registered
//!   validator or derivation gate is covered the moment it is registered. The
//!   derivation-gate descriptors own their anchors, so no authored
//!   derivation-gate row exists beside them. Every packaged conformance scenario
//!   is a probe and every probe names at least one negative control.
//! - `Evaluate`: the pure projection of the authored rows into the matrix,
//!   coverage counts and findings. It fails an invariant with no check
//!   (`InvariantWithoutCheck`) and a probe without a negative control
//!   (`ProbeWithoutNegativeControl`).
//! - `Gate`: `Check(<LandRoot>) -> Result<(), String>` runs the pure evaluation
//!   and validates every referenced gate, test anchor, scenario, probe token,
//!   evidence artifact and negative control against the tree. It also fails
//!   when a registered validator or packaged conformance scenario is absent
//!   from the matrix, and when a validator, derivation gate or named gate has
//!   no explicit input declaration (or an owner/digest input does not resolve).
//! - `Render`: deterministic Markdown and JSON projections of the matrix for
//!   reports and evidence review.
//! - `Gaps`: typed missing-check findings for known bug-class rules whose
//!   validator module exists but is not registered (or whose validator does not
//!   exist yet). Gaps are reported by the validator as `Info` rows and do not
//!   turn the gate red until they become matrix invariants.
//!
//! `Model`, `Registry`, `Evaluate` and `Render` live in the lower
//! `VerificationMatrix` leaf crate (`::VerificationMatrix::{Model, Registry,
//! Evaluate, Render}`); this module keeps the tree-checking `Gate` and `Tests`.
//!
//! ## Limits
//!
//! - Static and read-only: the gate never builds, launches or runs a packaged
//!   probe. Packaged probe evidence paths are templates written by `Maintain
//!   Test --Scenario <id> --Output <report.json>` after the build hold is
//!   lifted.
//! - Test anchors are checked lexically (file exists and contains the function
//!   or vitest title); the matrix does not execute tests.
//! - Rows reference the existing owners (`Validate::Registry`, `Gate::Fn`,
//!   `Scenario::Builtin`, `Scenario::Assertion`, `Scenario::Conformance`,
//!   `Ownership`) and duplicate none of them.

pub mod Gate;

#[cfg(test)]
mod Tests;

/// Descriptor rows for every registered validator and derivation gate in
/// registry order.
fn Descriptors() -> &'static [Gate_Descriptor] {

	static CELL: std::sync::OnceLock<Vec<Gate_Descriptor>> = std::sync::OnceLock::new();

	CELL
		.get_or_init(|| {
			let mut Out: Vec<Gate_Descriptor> = Vec::new();

			for Row in crate::Registry::Validators() {
				Out.push(Gate_Descriptor {
					Reference: Gate_Reference {
						Kind: Gate_Kind::Validator,
						Name: Row.Name,
					},
					Kind: Row.Kind,
					Suite: "Maintain.Validate",
					Description: Row.Description,
					Source: Row.Source,
					Unit_Tests: Row.Unit_Tests,
					Vitest_Tests: Row.Vitest_Tests,
					Negative_Controls: Row.Negative_Controls,
				});
			}

			for Row in crate::Registry::Derivation_Gates() {
				Out.push(Gate_Descriptor {
					Reference: Gate_Reference {
						Kind: Gate_Kind::Gate,
						Name: Row.Name,
					},
					Kind: Row.Kind,
					Suite: "Maintain.Gate",
					Description: Row.Description,
					Source: Row.Source,
					Unit_Tests: Row.Unit_Tests,
					Vitest_Tests: Row.Vitest_Tests,
					Negative_Controls: Row.Negative_Controls,
				});
			}

			Out
		})
		.as_slice()
}

/// The full verification matrix rows: the authored invariant rows plus one
/// generated coverage row per registered validator and derivation gate
/// descriptor.
pub fn Rows() -> &'static [Row] {

	static CELL: std::sync::OnceLock<Vec<Row>> = std::sync::OnceLock::new();

	CELL
		.get_or_init(|| {
			let mut Out: Vec<Row> = Vec::new();

			Out.extend_from_slice(::VerificationMatrix::Registry::Rows());

			Out.extend(::VerificationMatrix::Registry::Generated_Rows(Descriptors()));

			Out
		})
		.as_slice()
}

use ::VerificationMatrix::Model::{Gate_Descriptor, Gate_Kind, Gate_Reference, Row};
