//! # Test::StageCache::Support::Manual::Evict_Marker: Evict one stage marker entry from a scratch store.

/// Evict one stage marker entry from a scratch store.
pub(crate) fn Fn(Root: &Path, Namespace: &str, Name: &str) {
	let Some((Identity, _)) = Marker_For::Fn(Root, Namespace, Name) else {
		return;
	};

	let Ok(Key) = Identity.Key() else {
		return;
	};

	let _ = Manager_Of(Root).Evict(&Key);
}

use std::path::Path;

use Hosted::Stage::Cache::{Identity, Manager_Of};

use TestSupport::Stage::{Marker_For};
