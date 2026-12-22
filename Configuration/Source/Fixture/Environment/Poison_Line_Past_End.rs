//! # Maintain::Fixture::Environment::Poison_Line_Past_End: a line past the module end fails provenance
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: sets one resolving
//!   channel row's line to `1_000_000` in a scratch copy and requires
//!   `Baseline` to fail.

use std::path::Path;

use super::Baseline;
use super::Channel_Rows;
use super::Resolves;
use super::With_Scratch;
use super::Write_Channel_Rows;

/// A line past the end of the module fails provenance.
pub fn Fn(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "line-past-end", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(Row) = Rows
			.iter_mut()
			.find(|Each| Resolves(SourceRoot, &Each.Module, None))
		else {
			return Err(String::from("no channel row resolves to a module"));
		};

		Row.Line = Some(1_000_000);

		Write_Channel_Rows::Fn(Scratch, &Rows)?;

		match Baseline(Scratch, SourceRoot) {
			Ok(()) => {
				Err(String::from(
					"a line past the end of the file was not detected by provenance",
				))
			},

			Err(_) => Ok(()),
		}
	})
}
