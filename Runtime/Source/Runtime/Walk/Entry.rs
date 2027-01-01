//! # Walk::Entry: one directory entry the walk reached
//!
//! ## Contract
//!
//! - `WalkEntryRow`: the facts a fence or visitor asks about: `Path`,
//!   `Relative`, `Name`, `Directory` and `File`.
//! - `Struct::Fn(<Path>, <Relative>, <Name>, <Directory>, <File>) -> Self`:
//!   builds one entry from the facts a directory read already returned.
//! - `MUST NOT` touch the filesystem: `Directory` and `File` are passed in,
//!   never re-queried with another `metadata` call.
//!
//! ## Limits
//!
//! - Does not inspect the entry: `Directory` and `File` are the caller's
//!   answer, so a symbolic link is neither.
//! - Does not validate that `Path`, `Relative` and `Name` describe the same
//!   entry.
//!
//! Schema index: this file declares its child and owns `WalkEntryRow`.

#[path = "Entry/Fn.rs"]
pub mod Fn;

/// One directory entry the walk reached.
#[derive(Clone)]
pub struct WalkEntryRow {
	/// The absolute path of the entry.
	pub Path: PathBuf,

	/// The path relative to the walk's root.
	pub Relative: PathBuf,

	/// The entry's own name.
	pub Name: OsString,

	/// Whether the entry is a directory.
	pub Directory: bool,

	/// Whether the entry is a regular file.
	pub File: bool,
}

// Canonical RuntimeWalkEntryRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	WalkEntryRowKind,
	"RuntimeWalkEntryRow",
	WalkEntryRow,
	Columns = ["Path", "Relative", "Name", "Directory", "File"]
);

/// Canonical Container row for one WalkEntryRow.
pub type WalkEntryRowContainer = Carrier::Row<WalkEntryRowKind>;

impl WalkEntryRow {
	/// Wraps this WalkEntryRow row as one canonical Container row.
	pub fn As_Container(&self) -> WalkEntryRowContainer {
		WalkEntryRowContainer::From_Body(
			format!("RuntimeWalkEntryRow:{}", self.Directory),
			self.clone(),
		)
	}
}

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
};
