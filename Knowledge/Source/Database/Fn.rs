//! # Knowledge::Database::Fn: create a database
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result::Type<Type>`: creates a database at `Path`.
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl Type {
	/// Create a database at this path.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when redb cannot create the database.
	pub fn Fn(Path:&Path) -> Result::Type<Type> {
		Ok(Type {
			Inner:redb::Database::create(Path)
				.map_err(|Each| Enum::Knowledge(format!("{Each}")))?,
		})
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result};

use super::Type;
