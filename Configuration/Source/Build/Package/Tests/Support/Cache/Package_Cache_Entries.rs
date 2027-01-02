//! # Build::Package::Tests::Support::Cache::Package_Cache_Entries: list the live package cache entries under a cache root

/// List the live package cache entries under a cache root.
pub(crate) fn Fn(Root: &Path) -> Vec<Hosted::Cache::Entry::Entry> {
	Hosted::Stage::Cache::Manager_Of(Root)
		.Entries()
		.into_iter()
		.filter(|Entry| {
			Cache::Namespaces
				.iter()
				.any(|Each| *Each == Entry.Namespace.as_str())
		})
		.collect()
}

use std::path::Path;

use crate::Build::Package::Cache;
