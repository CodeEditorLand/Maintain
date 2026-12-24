//! # LibraryMaintain::Fixture::Environment::Poison::Apply::Poison_Digest_Mismatch: a recorded digest mismatch is detected
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: replaces one
//!   channel row's recorded source digest with a different 64-hex value in a
//!   scratch copy and requires `Digests_Match` to fail.

use std::path::Path;

use crate::Fixture::Environment::Scratch::Channel_Rows;
use crate::Fixture::Environment::Verify::Digests_Match;
use crate::Fixture::Environment::Scratch::With_Scratch;
use crate::Fixture::Environment::Scratch::Write_Channel_Rows;

/// A recorded source digest that differs from the module file is detected.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "digest-mismatch", |Scratch| {
		let mut Rows = Channel_Rows::Fn(Scratch)?;

		let Some(Row) = Rows.iter_mut().find(|Each| {
			Each.SourceSha256.is_some() && !Each.Module.is_empty()
		}) else {
			return Err(String::from("no channel row carries a source digest"));
		};

		let Zeroes = "0".repeat(64);

		let Recorded = Row.SourceSha256.clone().unwrap_or_default();

		Row.SourceSha256 = Some(match Recorded == Zeroes {
			true => "1".repeat(64),

			false => Zeroes,
		});

		Write_Channel_Rows::Fn(Scratch, &Rows)?;

		match Digests_Match::Fn(Scratch, SourceRoot) {
			Ok(()) => {
				Err(String::from("a recorded digest mismatch was not detected"))
			},

			Err(_) => Ok(()),
		}
	})
}
