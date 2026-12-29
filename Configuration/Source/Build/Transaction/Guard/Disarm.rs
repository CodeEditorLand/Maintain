//! # Build::Transaction::Guard::Disarm: Keep the modified file and delete the backup.

impl Struct {
	/// Keep the modified file and delete the backup.
	pub fn Disarm(&mut self) {
		self.Armed = false;

		match self.Active && self.Store.exists() {
			true => {
				let _ = fs::remove_file(&self.Store);
			},

			false => {},
		}
	}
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
