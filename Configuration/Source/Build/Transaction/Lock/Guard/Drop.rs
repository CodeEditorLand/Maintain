//! # Build::Transaction::Lock::Guard::Drop: remove the lock file when the guard leaves scope

impl Drop for Struct {
	fn drop(&mut self) {
		let _ = std::fs::remove_file(&self.Path);

		if let Some(Shared) = &self.Shared_Path {
			let _ = std::fs::remove_file(Shared);
		}
	}
}

use std::{
	fs::{File, OpenOptions, TryLockError},
	io::{Read, Seek, SeekFrom, Write},
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::Enum;

use super::Struct;
