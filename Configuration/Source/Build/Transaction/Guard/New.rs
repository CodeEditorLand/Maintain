//! # Build::Transaction::Guard::New: Back up `OriginalPath` and prepare to restore it.

impl Struct {

	/// Back up `OriginalPath` and prepare to restore it.
	///
	/// # Errors
	///
	/// Returns `Enum::Exists` when the backup path already exists and an `Enum`
	/// conversion when copying the original fails.
	pub fn New(OriginalPath:PathBuf, Description:String) -> Result<Self, Enum> {
		let BackupPath = OriginalPath.with_extension(format!(
			"{}{}",

			M!(OriginalPath.extension() |> Default).to_str().unwrap_or(""),

			BackupSuffix
		));

		match BackupPath.exists() {
			true => {
				Report::Warn(
					&BackupPath.display().to_string(),

					Word::Fail,

					"Backup file already exists.",
				);

				return Err(Enum::Exists(BackupPath));
			},

			false => {},
		}

		let mut BackupMade = false;

		match OriginalPath.exists() {
			true => {
				fs::copy(&OriginalPath, &BackupPath)?;

				Report::Detail(
					Word::Note,

					&[&format!(
						"Backed {} to {}",

						OriginalPath.display(),

						BackupPath.display()
					)],
				);

				BackupMade = true;
			},

			false => {},
		}

		Ok(Self {
			Active:BackupMade,
			Armed:true,
			Note:Description,
			Path:OriginalPath,
			Store:BackupPath,
		})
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
	Runtime::Report,
};

use super::Struct;
