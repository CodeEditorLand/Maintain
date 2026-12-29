//! # Build::Transaction::Lock::Guard: holds the lock file open until the build finishes

/// Holds the lock file open (and therefore locked) until the build finishes.
pub struct Struct {
	/// The lock file path that this guard owns.
	pub(super) Path:PathBuf,

	/// The open file whose advisory lock is held; closing it releases the
	/// lock.
	pub(super) _File:File,

	/// The shared-cache build lease file path, when one was acquired.
	pub(super) Shared_Path:Option<PathBuf>,

	/// The open shared-cache build lease file; closing it releases the lease.
	pub(super) _Shared:Option<File>,
}

pub mod Drop;

use std::{
	fs::{File, OpenOptions, TryLockError},
	io::{Read, Seek, SeekFrom, Write},
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::Enum;
