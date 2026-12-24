//! # Build::Transaction::Guard::Path: The path of the file this guard protects.

impl Struct {
	/// The path of the file this guard protects.
	pub fn Path(&self) -> &Path { &self.Path }
}

use std::{
	fs,
	path::{Path, PathBuf},
};
use Evidential::Record::Word::Enum::Enum as Word;
use crate::{Build::Contract::Error::Enum, Runtime::Report};

use super::Struct;

use crate::Build::Transaction::Guard::BackupSuffix::Const as BackupSuffix;
