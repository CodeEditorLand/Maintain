//! # Provenance::Check::Ledger::Coverage: classify every non-retired ledger row's artifact coverage

/// Classify every non-retired ledger row as certificate-covered, gate-covered,
/// directive-only or uncovered. Read-only.
///
/// # Errors
///
/// Returns a message when the generation ledger cannot be read.
pub fn Fn(Root: &Path) -> Result<Coverage, String> {
	Coverage_From::Fn(Root, &crate::Registry::Ledger::Fn())
}

use std::path::Path;

use crate::Provenance::Check::Coverage;

use super::Coverage_From;
