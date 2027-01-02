//! # VerificationMatrix::Registry: generated matrix rows and named gate inputs
//!
//! ## Contract
//!
//! - `Rows()`: the authored invariant rows; empty now that matrix authored rows
//!   are retired (coverage rows are generated only).
//! - `Generated_Rows(Descriptors)`: the procedural coverage rows for every
//!   registered validator and derivation gate, derived from the canonical
//!   registry descriptors (`Registry::Validators::Fn` and
//!   `Registry::Derivation::Gates::Fn` through Maintain's
//!   `VerificationMatrix::Rows`). Each generated row carries the descriptor's
//!   typed `Kind`, owning `Source`, real `Unit_Tests`/`Vitest_Tests` anchors
//!   and `Negative_Controls`; the derivation-gate descriptors are the one owner
//!   of those rows, so no authored derivation-gate row exists beside them.
//! - `Gate_Inputs()`: explicit input declarations (files, owners, digests) for
//!   every named `Gate::Fn` gate referenced by the matrix or ledger gates,
//!   derived from the `GeneratorRegistry` rows whose `Gate` names each gate plus
//!   shared harness/profile bases and minimal extras (`Gate_Inputs::Fn`).
//! - `Gaps()`: known bug-class rules with no registered check; empty now that
//!   the matrix no longer evaluates gaps.
//!
//! ## Limits
//!
//! - Pure data: the schema and generated rows only; Maintain owns descriptor
//!   collection and consumers. No hand-maintained authored row or path#Test
//!   anchor list remains in this crate.

/// The authored verification matrix rows (empty; generated coverage only).
pub fn Rows() -> &'static [Row] {
	&[]
}

pub fn Generated_Rows(Descriptors: &'static [Gate_Descriptor]) -> Vec<Row> {
	let mut Out: Vec<Row> = Vec::with_capacity(Descriptors.len());

	for Descriptor in Descriptors {
		Out.push(Row {
			ID: Descriptor.Reference.Name,

			Kind: Descriptor.Kind,

			Statement: Descriptor.Description,

			Source: Descriptor.Source,

			Structural_Gates: std::slice::from_ref(&Descriptor.Reference),

			Unit_Tests: Descriptor.Unit_Tests,

			Vitest_Tests: Descriptor.Vitest_Tests,

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: Descriptor.Negative_Controls,
		});
	}

	Out
}

/// Explicit inputs for named `Gate::Fn` gates referenced by the matrix or
/// ledger; derived from `GeneratorRegistry` rows whose `Gate` names the gate
/// plus the shared harness/profile bases and minimal extras in `Gate_Inputs`.
pub fn Gate_Inputs() -> &'static [Gate_Input] {
	crate::Gate_Inputs::Fn()
}

/// Known bug-class rules with no effective registered check yet.
pub fn Gaps() -> &'static [Gap] {
	static GAPS: &[Gap] = &[];

	GAPS
}

use super::Model::{Gap, Gate_Descriptor, Gate_Input, Row};
