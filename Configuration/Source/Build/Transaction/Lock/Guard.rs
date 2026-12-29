//! # Build::Transaction::Lock::Guard: holds the lock file open until the build finishes

/// Holds the lock file open (and therefore locked) until the build finishes.
pub struct Struct {
	/// The lock file path that this guard owns.
	pub(super) Path:PathBuf,

	/// The open file whose advisory lock is held; closing it releases the
	/// lock.
	pub(super) _File:File,
}

pub mod Drop;

use std::{
	fs::{File, OpenOptions, TryLockError},
	io::{Read, Seek, SeekFrom, Write},
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::Enum;
