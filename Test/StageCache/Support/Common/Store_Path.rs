//! # Test::StageCache::Support::Common::Store_Path: Return the scratch root's Target/Knowledge.redb path.

/// Return the scratch root's Target/Knowledge.redb path.
pub(crate) fn Fn(Root: &Path) -> PathBuf { Root.join("Target/Knowledge.redb") }

use std::path::{Path, PathBuf};
