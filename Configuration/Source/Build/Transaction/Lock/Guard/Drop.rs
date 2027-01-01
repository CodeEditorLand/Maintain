//! # Build::Transaction::Lock::Guard::Drop: remove the lock file when the guard leaves scope

impl Drop for LockGuardRow {

	fn drop(&mut self) {
		let _ = std::fs::remove_file(&self.Path);

		if let Some(Shared) = &self.Shared_Path {
			let _ = std::fs::remove_file(Shared);
		}
	}
}

use std::{
	path::{
		Path,
	},
};

use super::LockGuardRow;
