//! # Derivation::Catalog::Ledger_Findings: strict published generation-ledger comparison
//!
//! ## Contract
//!
//! - `Fn(Root: &Path) -> Vec<Finding>`: delegates to `Registry::Drift::Findings::Fn(Root)`, comparing published `DerivedGenerationRegistry` rows with the typed registry tables.
//!
//! ## Limits
//!
//! - Read-only; findings belong to the registry owner.

/// Compare the published `DerivedGenerationRegistry` rows with the typed
/// registry tables; delegates to the strict registry check. Read-only.
pub fn Fn(Root: &Path) -> Vec<Finding> {
	crate::Registry::Drift::Findings::Fn(Root)
}

use std::path::Path;

use Hosted::Derivation::Finding;
