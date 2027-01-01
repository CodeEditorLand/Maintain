//! # Build::Transaction::Guard::New: Back up `OriginalPath` and prepare to restore it.

impl TransactionGuard {

	/// Back up `OriginalPath` and prepare to restore it.
	///
	/// # Errors
	///
	/// Returns `Enum::Exists` when the backup path already exists and an `Enum`
	/// conversion when copying the original fails.
	pub fn New(OriginalPath:PathBuf, Description:String) -> Result<Self, BuildError> {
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

				return Err(BuildError::Exists(BackupPath));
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
	path::{
		Path,
		PathBuf,
	},
};

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;

use ::BuildError::BuildError;

use crate::Build::{
	Transaction::Guard::BackupSuffix::Const as BackupSuffix,
};

use super::TransactionGuard;
