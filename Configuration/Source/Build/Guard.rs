//! # Build::Guard: restore one file on drop
//!
//! ## Contract
//!
//! - `Struct::New(&PathBuf, String) -> Result<Self, Enum>`: copies an existing
//!   file to a `.Backup` sibling and arms restore on drop.
//! - `Path(&self) -> &Path` and `Store(&self) -> &Path`: the protected path and
//!   its backup path.
//! - `Disarm(&mut self)`: keeps the modified file and deletes the backup.
//! - `Drop`: restores the original from the backup when armed, active and the
//!   backup exists, then deletes the backup.
//! - `MUST` an existing backup path is refused with `Enum::Exists`, never
//!   overwritten (mechanism: `match` plus `Result`).
//! - `MUST NOT` panic on a failed restore; the failure is logged with
//!   `Report::Warn` (mechanism: `match` on `fs::copy`).
//!
//! ## Limits
//!
//! - Does not create a backup when the original file is absent (`Active` stays
//!   false) and does not restore in that case.
//! - Does not propagate restore or backup-deletion failures to the caller.
//!
//! Implementation detail: `BackupSuffix` is the suffix this guard alone
//! appends, and `drop` is the trait method's mandatory spelling.

use std::{
	fs,
	path::{Path, PathBuf},
};

use Evidential::Word;

use crate::{Build::Error::Enum, Runtime::Report};

/// The suffix appended to a backed-up file's extension.
const BackupSuffix:&str = ".Backup";

/// The backup of one file, restored when the guard is dropped.
pub struct Struct {

	/// The path to the file that will be modified.
	Path:PathBuf,

	/// The path to the backup file this guard created.
	Store:PathBuf,

	/// Whether a backup was actually created.
	Active:bool,

	/// Whether the guard is armed to restore on drop.
	Armed:bool,

	/// A note for the log.
	Note:String,
}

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

	/// The path of the file this guard protects.
	pub fn Path(&self) -> &Path { &self.Path }

	/// The path of the backup this guard created.
	pub fn Store(&self) -> &Path { &self.Store }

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

/// Restore the original file when the guard leaves scope.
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
