//! # Build::Transaction::Guard::Drop: restore the original file when the guard leaves scope

impl Drop for Struct {
	fn drop(&mut self) {
		// Only restore if armed (build failed) and a backup is active.
		match self.Armed && self.Active && self.Store.exists() {
			true => {
				Report::Detail(
					Word::Note,
					&[&format!(
						"Restoring {} from {}...",
						self.Path.display(),
						self.Store.display()
					)],
				);

				match fs::copy(&self.Store, &self.Path) {
					Ok(_) => {
						Report::Detail(Word::Pass, &["Restore successful."]);

						match fs::remove_file(&self.Store) {
							Ok(_) => {},

							Err(Cause) => {
								Report::Warn(
									&self.Store.display().to_string(),
									Word::Fail,
									&format!(
										"Failed to delete backup: {Cause}"
									),
								);
							},
						}
					},

					Err(Cause) => {
						Report::Warn(
							&self.Path.display().to_string(),
							Word::Fail,
							&format!(
								"Restore FAILED: {Cause}. {} is now \
								 inconsistent.",
								self.Path.display()
							),
						);
					},
				}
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
	Build::Contract::Error::Enum,
};
use ::Runtime::Report;
use super::Struct;
