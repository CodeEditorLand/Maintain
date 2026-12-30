//! # Knowledge::Database::Open: open an existing database
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result::Type<Type>`: opens an existing database at `Path`.
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl Type {
	/// Open an existing database at this path.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when redb cannot open the database.
	pub fn Open(Path:&Path) -> Result::Type<Type> {
		Ok(Type {
			Inner:redb::Database::open(Path)
				.map_err(|Each| Enum::Knowledge(format!("{Each}")))?,
		})
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result};

use super::Type;
