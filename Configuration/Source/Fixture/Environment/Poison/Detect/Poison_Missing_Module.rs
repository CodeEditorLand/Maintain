//! # LibraryMaintain::Fixture::Environment::Poison::Detect::Poison_Missing_Module: a missing module fails provenance
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: points the first
//!   channel row's module at a missing path in a scratch copy and requires
//!   `Baseline` to fail.

use std::path::Path;

use crate::Fixture::Environment::Verify::Baseline;
use crate::Fixture::Environment::Scratch::Channel_Rows;
use crate::Fixture::Environment::Scratch::With_Scratch;
use crate::Fixture::Environment::Scratch::Write_Channel_Rows;

/// A module missing under the pinned source fails provenance.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "missing-module", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(Row) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Row.Module = String::from("vs/__poison_missing__/module.ts");

		Write_Channel_Rows::Fn(Scratch, &Rows)?;

		match Baseline::Fn(Scratch, SourceRoot) {
			Ok(()) => {
				Err(String::from(
					"a missing module was not detected by provenance",
				))
			},

			Err(_) => Ok(()),
		}
	})
}
