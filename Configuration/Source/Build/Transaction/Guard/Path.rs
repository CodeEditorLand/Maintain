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
use ::Runtime::Report;

use ::BuildError::Enum;

use crate::Build::{
	Transaction::Guard::BackupSuffix::Const as BackupSuffix,
};
use super::Struct;
