//! # Test::Provenance::Support::Ledger::Scratch: create one scratch directory for a provenance fixture.

/// Create one scratch directory for a provenance fixture.
pub(crate) fn Fn(Name: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("land-provenance", Name)
}

use std::path::PathBuf;
