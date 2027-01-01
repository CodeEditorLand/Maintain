//! # Transfer: a tree copied into another, or a repository moved
//!
//! ## Contract
//!
//! - `TransferTransfer`: one tree copied into another, with `Source`,
//!   `Destination` and every source file as `File::TransferFile` sorted by
//!   `Relative`.
//! - `MUST` decide sameness by byte equality; timestamps and digests are never
//!   consulted (mechanism: `Copy::Same` compares full bytes).
//! - Refuses a deletion: the plan names files to write and never files to
//!   remove, so extra destination files are left alone (mechanism: plan built
//!   from the source walk only).
//! - Refuses a write without `--apply`: `Copy::Fn` prints the plan and writes
//!   only when `Apply` is true (mechanism: `match` on `Apply`).
//! - Refuses a repository move without a destination organisation:
//!   `Repository::Fn` returns `Enum::Refused` before any call (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Owns only the `TransferTransfer` entry shape; `Copy`, `File` and
//!   `Repository` own walking, comparing, copying and the move.
//! - Does not make a repository move repeatable; `Repository` checks the source
//!   and destination first because the API call is not idempotent.
//! - Does not hash files; sameness is byte equality of the two sides.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Lexeme;

pub mod Copy;

pub mod File;

pub mod Repository;

/// One tree copied into another, and what would change.
#[derive(Debug, Clone)]
pub struct TransferTransfer {
	/// The tree the files are read from.
	pub Source: PathBuf,

	/// The tree the files are written into.
	pub Destination: PathBuf,

	/// Every file the source holds, sorted by its relative path.
	pub Files: Vec<File::TransferFile>,
}

// Canonical TransferTransferTransfer Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	TransferTransferKind,
	"TransferTransferTransfer",
	TransferTransfer,
	Columns = ["Source", "Destination", "Files"]
);
/// Canonical Container row for one TransferTransfer.
pub type TransferTransferContainer = Carrier::Row<TransferTransferKind>;

impl TransferTransfer {
	/// Wraps this TransferTransfer row as one canonical Container row.
	pub fn As_Container(&self) -> TransferTransferContainer {
		TransferTransferContainer::From_Body(
			String::from("TransferTransferTransfer"),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
