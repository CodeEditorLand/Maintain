//! # Test::Provenance::Support::Shard::Certificate_Outcomes: return the certificate stage outcomes for Cert.json.

/// Return the certificate stage outcomes for Cert.json.
pub(crate) fn Fn(
	Root: &Path,
) -> Vec<LibraryMaintain::Validate::Incremental::Outcome_Row> {
	LibraryMaintain::Validate::Incremental::Outcomes(Root)
		.into_iter()
		.filter(|Each| {
			Each.Stage == LibraryMaintain::Validate::Certificate::Stage
				&& Each.Name == "Cert.json"
		})
		.collect()
}

use std::path::Path;
