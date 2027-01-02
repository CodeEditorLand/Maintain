//! # Provenance::Check::Verify::Fn: verify every provenance row and digest

/// Verify every provenance row and digest; return all findings.
pub fn Fn(Root: &Path) -> Result<Vec<Finding>, String> {
	Fn_From::Fn(Root, &crate::Registry::Ledger::Fn())
}

use std::path::Path;

use crate::Provenance::Check::Finding;

use super::Fn_From;
