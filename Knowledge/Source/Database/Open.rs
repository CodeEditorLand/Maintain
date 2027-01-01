//! # Knowledge::Database::Open: open an existing database
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result::Type<Type>`: opens an existing database at `Path`.
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl KnowledgeDatabase {
	/// Open an existing database at this path.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when redb cannot open the database.
	pub fn Open(Path: &Path) -> Result::ErrorResultType<KnowledgeDatabase> {
		Ok(KnowledgeDatabase {
			Inner: redb::Database::open(Path).map_err(|Each| {
				RuntimeErrorEnum::Knowledge(format!("{Each}"))
			})?,
		})
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeDatabase;
