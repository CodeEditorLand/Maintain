//! # Build::Transaction::Guard::Store: The path of the backup this guard created.

use std::{
	fs,
	path::{Path, PathBuf},
};
use Evidential::Record::Word::Enum::Enum as Word;
use crate::{Build::Contract::Error::Enum, Runtime::Report};

use super::Struct;

use crate::Build::Transaction::Guard::BackupSuffix::Const as BackupSuffix;

impl Struct {
	/// The path of the backup this guard created.
	pub fn Store(&self) -> &Path { &self.Store }
}
