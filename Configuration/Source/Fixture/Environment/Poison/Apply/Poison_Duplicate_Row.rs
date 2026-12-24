//! # LibraryMaintain::Fixture::Environment::Poison::Apply::Poison_Duplicate_Row: a duplicate row key is refused
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: duplicates the
//!   first channel row in a scratch copy and requires `Store::Contract::Channel::Write`
//!   to refuse it.
//!
//! ## Limits
//!
//! - Ignores the source root; only the store copy is written.

/// A duplicate row key is refused by `Store::Contract::Channel::Write`.
pub fn Fn(StorePath:&Path, _SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "duplicate-row", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(First) = Rows.first().cloned() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Rows.push(First);

		if Store::Contract::Channel::Write(Scratch, &Rows).is_ok() {
			return Err(String::from(
				"a duplicate row key was accepted by the store",
			));
		}

		Ok(())
	})
}

use std::path::Path;

use crate::Fixture::Environment::Scratch::Channel_Rows;
use crate::Fixture::Environment::Scratch::With_Scratch;
