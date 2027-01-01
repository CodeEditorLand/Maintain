//! # Knowledge::ReadOnly::Open: open an existing database read-only
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result::Type<Type>`: opens an existing database read-only
//!   with integrity checking enabled on open.
//! - Refuses a missing or corrupt file when `open_read_only` fails (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl KnowledgeReadOnly {
	/// Open an existing database read-only, verifying its integrity.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the file is missing, corrupt, or cannot
	/// be opened read-only.
	pub fn Open(Path: &Path) -> Result::ErrorResultType<KnowledgeReadOnly> {
		let mut Builder = redb::Builder::new();

		Builder.set_check_integrity_on_open(true);

		Ok(KnowledgeReadOnly {
			Inner: Builder.open_read_only(Path).map_err(|Each| {
				RuntimeErrorEnum::Knowledge(format!("{Each}"))
			})?,
		})
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeReadOnly;
