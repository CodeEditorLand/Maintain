//! # LibraryMaintain::Fixture::Environment::Poison::Detect::Poison_Tamper_Row: a tampered channel id changes the fixture text
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: appends `-poisoned`
//!   to the first channel row's id in a scratch copy and requires the fixture
//!   text to change.
//!
//! ## Limits
//!
//! - Ignores the source root; only the store copy is read.

use std::path::Path;

use crate::Fixture::Environment::Scratch::Channel_Rows;
use crate::Fixture::Environment::Verify::Fixture;
use crate::Fixture::Environment::Scratch::With_Scratch;
use crate::Fixture::Environment::Scratch::Write_Channel_Rows;

/// A tampered channel id changes the fixture text.
pub fn Fn(StorePath:&Path, _SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "tamper-store-row", |Scratch| {
		let Before = Fixture::Fn(StorePath);

		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(First) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		First.ID = format!("{}-poisoned", First.ID);

		Write_Channel_Rows::Fn(Scratch, &Rows)?;

		if Fixture::Fn(Scratch) == Before {
			return Err(String::from(
				"a tampered store row left the fixture text unchanged",
			));
		}

		Ok(())
	})
}
