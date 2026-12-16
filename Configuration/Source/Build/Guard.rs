//! # Build::Guard: restore one file on drop
//!
//! ## What this is
//!
//! The RAII guard around one configuration file: it copies the file to a
//! `.Backup` sibling when it is created, restores it when it is dropped,
//! and can be disarmed when the edit is meant to survive.
//!
//! ## Why it exists
//!
//! A build edits `Cargo.toml`, `tauri.conf.json` and `Info.plist` and must
//! leave all three exactly as it found them, even when the command fails or
//! panics. Tying the restore to a destructor is the only shape that holds on
//! every exit path.
//!
//! ## What it refuses
//!
//! - A silent overwrite: an existing backup is an error, not a clobber.
//! - A second backup name: the suffix is stated once.
//! - A panicking restore: a failed restore is logged, never raised.
//!
//! Implementation detail: `BackupSuffix` is the suffix this guard alone
//! appends, and `drop` is the trait method's mandatory spelling.

use std::{
	fs,
	path::{Path, PathBuf},
};

use FactoryMacro::T;

use crate::{
	Build::Error::Enum,
	Runtime::Report::{self, Word},
};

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
	pub fn New(OriginalPath:PathBuf, Description:String) -> Result<Self, Enum> {
		let BackupPath = OriginalPath.with_extension(format!(
			"{}{}",
			T!(OriginalPath.extension() |> Default).to_str().unwrap_or(""),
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
			Path:OriginalPath,
			Store:BackupPath,
			Active:BackupMade,
			Armed:true,
			Note:Description,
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
