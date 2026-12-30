//! # Build::Transaction::Guard::Store: The path of the backup this guard created.

impl Struct {
	/// The path of the backup this guard created.
	pub fn Store(&self) -> &Path { &self.Store }
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use Evidential::Record::Word::Enum::Enum as Word;
use ::Runtime::Report;

use ::BuildError::Enum;

use crate::Build::{
	Transaction::Guard::BackupSuffix::Const as BackupSuffix,
};
use super::Struct;
