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

use crate::{
	Build::{
		Contract::Error::Enum,
		Transaction::Guard::BackupSuffix::Const as BackupSuffix,
	},
};
use ::Runtime::Report;
use super::Struct;
