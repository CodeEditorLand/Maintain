//! # LibraryMaintain::Fixture::Environment::Poison::Table::Poison_Truncated_Store: a truncated store is detected
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: truncates a scratch
//!   copy to `min(length / 2, 4096)` bytes and requires `Baseline` to fail or
//!   the fixture text to change.
//!
//! ## Limits
//!
//! - Detection is either a failed baseline check or a changed fixture text; a
//!   truncated store that still opens with surviving rows counts as changed.

use std::path::Path;

use crate::Fixture::Environment::Verify::Baseline;
use crate::Fixture::Environment::Verify::Fixture;
use crate::Fixture::Environment::Scratch::With_Scratch;

/// A truncated store is detected when the environment cannot read it.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	With_Scratch::Fn(StorePath, "truncated-store", |Scratch| {
		let Before = Fixture::Fn(StorePath);

		let Length = std::fs::metadata(Scratch)
			.map_err(|Each| format!("store metadata: {Each}"))?
			.len();

		std::fs::OpenOptions::new()
			.write(true)
			.open(Scratch)
			.map_err(|Each| format!("store open: {Each}"))?
			.set_len(std::cmp::min(Length / 2, 4096))
			.map_err(|Each| format!("store truncate: {Each}"))?;

		// Detection is either a failed baseline check or a fixture text that
		// differs from the unpoisoned store: a truncated store may still open
		// with its surviving rows intact, and that is still a detected change.
		let Failed = Baseline::Fn(Scratch, SourceRoot).is_err();

		if !Failed && !(Fixture::Fn(Scratch) != Before) {
			return Err(String::from(
				"a truncated store was not detected by the environment",
			));
		}

		Ok(())
	})
}
