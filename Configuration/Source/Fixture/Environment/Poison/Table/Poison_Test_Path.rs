//! # LibraryMaintain::Fixture::Environment::Poison::Table::Poison_Test_Path: a test-path row is detected
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: sets the first
//!   channel row's module to a test path in a scratch copy and requires
//!   `No_Test_Fixtures` to fail.
//!
//! ## Limits
//!
//! - Ignores the source root; only the store copy is read.

use std::path::Path;

use crate::Fixture::Environment::Scratch::Channel_Rows;
use crate::Fixture::Environment::Verify::No_Test_Fixtures;
use crate::Fixture::Environment::Scratch::With_Scratch;
use crate::Fixture::Environment::Scratch::Write_Channel_Rows;

/// A row whose module is a test path is detected by `No_Test_Fixtures`.
pub fn Fn(StorePath:&Path, _SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "test-path-row", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(Row) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Row.Module = String::from("vs/poison/test/module.ts");

		Write_Channel_Rows::Fn(Scratch, &Rows)?;

		match No_Test_Fixtures::Fn(Scratch) {
			Ok(()) => Err(String::from("a test path row was not detected")),

			Err(_) => Ok(()),
		}
	})
}
