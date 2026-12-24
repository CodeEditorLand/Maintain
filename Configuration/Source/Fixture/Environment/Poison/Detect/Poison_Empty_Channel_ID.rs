//! # LibraryMaintain::Fixture::Environment::Poison::Detect::Poison_Empty_Channel_ID: an empty channel id is refused
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: empties the first
//!   channel row's id in a scratch copy and requires `Store::Contract::Channel::Write` to
//!   refuse it.
//!
//! ## Limits
//!
//! - Ignores the source root; only the store copy is written.

use std::path::Path;

use crate::Fixture::Environment::Scratch::Channel_Rows;
use crate::Fixture::Environment::Scratch::With_Scratch;

/// An empty channel id is refused by `Store::Contract::Channel::Write`.
pub fn Fn(StorePath:&Path, _SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "empty-channel-id", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(First) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		First.ID = String::new();

		if Store::Contract::Channel::Write(Scratch, &Rows).is_ok() {
			return Err(String::from(
				"an empty channel id was accepted by the store",
			));
		}

		Ok(())
	})
}
