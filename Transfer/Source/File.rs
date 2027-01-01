//! # Transfer::File: one file a transfer would carry
//!
//! ## Contract
//!
//! - `TransferFile`: one source file a transfer would carry: `Path`, `Relative` and
//!   `Same`.
//! - `MUST` record sameness from a full byte comparison of both sides, never
//!   from a timestamp or a size (mechanism: `Copy::Same`).
//!
//! ## Limits
//!
//! - Describes one file only; the caller decides whether to copy it.
//! - Does not compare the files itself; `Copy::Build` fills `Same`.
//! - Nothing at this level: declaration file; `Copy` owns walking, comparing
//!   and copying.

/// One file a transfer would carry.
#[derive(Debug, Clone)]
pub struct TransferFile {

	/// The file in the source tree.
	pub Path: PathBuf,

	/// The path below the source root, which the destination mirrors.
	pub Relative: PathBuf,

	/// Whether the destination already holds these exact bytes.
	pub Same: bool,
}

// Canonical TransferTransferFile Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	TransferFileKind,

	"TransferTransferFile",

	TransferFile,

	Columns = ["Path", "Relative", "Same"]
);

/// Canonical Container row for one TransferFile.
pub type TransferFileContainer = Carrier::Row<TransferFileKind>;

impl TransferFile {

	/// Wraps this TransferFile row as one canonical Container row.
	pub fn As_Container(&self) -> TransferFileContainer {
		TransferFileContainer::From_Body(
			format!("TransferTransferFile:{}", self.Same),

			self.clone(),
		)
	}
}

use std::path::PathBuf;
