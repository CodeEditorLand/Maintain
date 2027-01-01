//! # Knowledge::Database::Fn: create a database
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result::Type<Type>`: creates a database at `Path`.
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl KnowledgeDatabase {
	/// Create a database at this path.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when redb cannot create the database.
	pub fn Fn(Path: &Path) -> Result::ErrorResultType<KnowledgeDatabase> {
		Ok(KnowledgeDatabase {
			Inner: redb::Database::create(Path).map_err(|Each| {
				RuntimeErrorEnum::Knowledge(format!("{Each}"))
			})?,
		})
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeDatabase;
