//! # Test::StageCache::Support::Common::Remove_Output_Object: Remove a cached output object and tree for one output.

/// Remove a cached output object and tree for one output.
pub(crate) fn Fn(Root: &Path, Output: &Output) {
	for At in [
		Object_Of(Root, &Output.Digest),
		Manager_Of(Root).Root().join("trees").join(&Output.Digest),
	] {
		if At.is_file() {
			std::fs::remove_file(&At).expect("remove cached output content");
		}
	}
}

use std::path::Path;

use Hosted::Stage::Cache::{Manager_Of, Output};

use crate::Support::Common::Object_Of::Fn as Object_Of;
