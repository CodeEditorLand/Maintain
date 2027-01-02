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
//!   coverage row per registered `Registry::Validators::Fn` row and per
//!   registered `Registry::Derivation::Gates::Fn` row, derived from their
//!   descriptors (`Descriptors()`: reference, typed `Kind`, suite and owning
//!   `Source`, registry description, unit/vitest test anchors and negative
//!   controls); no hand-maintained validator/gate coverage list exists, so a
//!   newly registered validator or derivation gate is covered the moment it is
//!   registered. The derivation-gate descriptors own their anchors, so no
//!   authored derivation-gate row exists beside them. Every packaged
//!   conformance scenario is a probe and every probe names at least one
//!   negative control.
//! - `Gate`, `Evaluate` and `Render` were removed with the authored matrix rows;
//!   `Gaps` is empty. Test anchors are validated through normal tests over the
//!   derived `SourceInventory` test registry
//!   (`SourceInventory::Test_Registry::Require`), not a matrix gate or source
//!   text scan.
//!
//! `Model`, `Registry` and `Gate_Inputs` live in the lower `VerificationMatrix`
//! leaf crate (`::VerificationMatrix::{Model, Registry, Gate_Inputs}`); this
//! module owns descriptor collection and the full generated row set.
//!
//! ## Limits
//!
//! - Static typed descriptors and rows only: the matrix never builds, launches
//!   or runs a packaged probe, and no authored row or hand-maintained
//!   validator/gate coverage list remains.
//! - Rows reference the existing owners (`Validate::Registry`, `Gate::Fn`,
//!   `Scenario::Builtin`, `Scenario::Assertion`, `Scenario::Conformance`,
//!   `Ownership`) and duplicate none of them.

/// Descriptor rows for every registered validator and derivation gate in
/// registry order.
fn Descriptors() -> &'static [Gate_Descriptor] {
	static CELL: std::sync::OnceLock<Vec<Gate_Descriptor>> =
		std::sync::OnceLock::new();

	CELL.get_or_init(|| {
		let mut Out: Vec<Gate_Descriptor> = Vec::new();

		for Row in crate::Registry::Validators::Fn() {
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

		for Row in crate::Registry::Derivation::Gates::Fn() {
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

	CELL.get_or_init(|| {
		let mut Out: Vec<Row> = Vec::new();

		Out.extend_from_slice(::VerificationMatrix::Registry::Rows());

		Out.extend(::VerificationMatrix::Registry::Generated_Rows(
			Descriptors(),
		));

		Out
	})
	.as_slice()
}

use ::VerificationMatrix::Model::{
	Gate_Descriptor,
	Gate_Kind,
	Gate_Reference,
	Row,
};
