//! # Build::Transaction::Lock::Guard::Drop: remove the lock file when the guard leaves scope

use std::{
	fs::{File, OpenOptions, TryLockError},
	io::{Read, Seek, SeekFrom, Write},
	path::{Path, PathBuf},
};
use crate::Runtime::Error::Enum;

use super::Struct;

impl Drop for Struct {
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.Path); }
}
