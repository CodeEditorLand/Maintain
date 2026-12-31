//! # Format::Model::Run::Merge: Combine two outcomes of the same file: changed if either changed.
//!
//! ## Contract
//!
//! - `Fn`: Combine two outcomes of the same file: changed if either changed.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// Combine two outcomes of the same file: changed if either changed.
pub fn Fn(A:Outcome::FormatOutcomeRow, B:Outcome::FormatOutcomeRow) -> Outcome::FormatOutcomeRow {
	Outcome::FormatOutcomeRow {
		Changed:A.Changed || B.Changed,

		Kind:B.Kind,

		Path:B.Path.clone(),

		Skipped:A.Skipped && B.Skipped,
	}
}

use std::path::Path;

use crate::{
	Kind,
	Outcome,
};
