//! # Provenance::Check::Model::Coverage: per-row artifact coverage over the generation ledger
//!
//! ## Contract
//!
//! - `Coverage`: per-row artifact coverage over the generation ledger:
//!   `Certificate` rows cover a declared canonical certificate, `Gate` rows
//!   have outputs covered by a named gate/validator and no certificate,
//!   `Directive` rows emit no artifact (`DirectiveOnly`), and `Uncovered` rows
//!   have outputs and neither a certificate nor a gate.
//! - `Measure`: container single-unit measurement of ledger coverage: covered
//!   rows over all classified rows.
//!
//! ## Limits
//!
//! - Pure value shape and measurement; classification stays in
//!   `Provenance::Check::Ledger::Coverage_From`.

/// Per-row artifact coverage over the generation ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coverage {
	/// Rows covered by a declared canonical certificate.
	pub Certificate: ContainerCount,

	/// Rows with outputs covered by a named gate/validator and no certificate.
	pub Gate: ContainerCount,

	/// Rows that emit no artifact (`DirectiveOnly`).
	pub Directive: ContainerCount,

	/// Rows with outputs and neither a certificate nor a gate.
	pub Uncovered: Vec<Finding>,
}

pub mod Measure;

use Common::Notice::ContainerCount;

use crate::Provenance::Check::Finding;
