//! # Test::VerifyCacheGc::Support::Names: sorted cache entry names under one namespace

/// Sorted cache entry names under one namespace.
pub(crate) fn Fn(Root: &Path, Namespace: &str) -> Vec<String> {
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let mut Out: Vec<String> = Manager
		.Entries()
		.into_iter()
		.filter(|Each| Each.Namespace == Namespace)
		.map(|Each| Each.Name)
		.collect();

	Out.sort();

	Out
}

use std::path::Path;
