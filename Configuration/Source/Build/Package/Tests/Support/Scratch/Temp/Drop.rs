//! # Build::Package::Tests::Support::Scratch::Temp::Drop: remove the scratch directory when dropped

impl Drop for Struct {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Path); }
}

use super::Struct;
