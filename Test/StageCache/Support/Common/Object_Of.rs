//! # Test::StageCache::Support::Common::Object_Of: Return the stage-cache object path for one digest under a root.

/// Return the stage-cache object path for one digest under a root.
pub(crate) fn Fn(Root: &Path, Digest: &str) -> PathBuf {
	Manager_Of(Root).Root().join("objects").join(Digest)
}

use std::path::{Path, PathBuf};

use Hosted::Stage::Cache::{Manager_Of};
