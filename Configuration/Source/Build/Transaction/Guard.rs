//! # Build::Transaction::Guard: restore one file on drop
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

pub mod BackupSuffix;

pub mod New;

pub mod Path;

pub mod Store;

pub mod Disarm;

pub mod Drop;

use std::{fs, path::PathBuf};

use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::{
		Contract::Error::Enum,
		Transaction::Guard::BackupSuffix::Const as BackupSuffix,
	},
};
use ::Runtime::Report;
