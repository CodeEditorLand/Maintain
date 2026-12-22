//! # Maintain::Fixture::Environment::Poison_Duplicate_Row: a duplicate row key is refused
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: duplicates the
//!   first channel row in a scratch copy and requires `Store::Channel::Write`
//!   to refuse it.
//!
//! ## Limits
//!
//! - Ignores the source root; only the store copy is written.

use std::path::Path;

use super::Channel_Rows;
use super::With_Scratch;

/// A duplicate row key is refused by `Store::Channel::Write`.
pub fn Fn(
	StorePath:&Path,

	_SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "duplicate-row", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(First) = Rows.first().cloned() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Rows.push(First);

		if Store::Channel::Write(Scratch, &Rows).is_ok() {
			return Err(String::from(
				"a duplicate row key was accepted by the store",
			));
		}

		Ok(())
	})
}
