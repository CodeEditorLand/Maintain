//! # Test::VerifyCacheGc::Support::Identity: build one verification identity from fixed digests

/// Build one verification identity from fixed digests.
pub(crate) fn Fn(
	Namespace: &str,

	Stage: &str,

	Name: &str,

	Generator: &str,
) -> Hosted::Stage::Cache::Identity {
	Incremental::Identity_From_Digests(
		Namespace,
		Stage,
		Name,
		"input-digest",
		"owner-digest",
		Generator,
		"configuration-digest",
	)
	.expect("verification identity")
}

use LibraryMaintain::Validate::Incremental;
