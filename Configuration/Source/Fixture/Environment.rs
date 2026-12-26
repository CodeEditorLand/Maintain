//! # LibraryMaintain::Fixture::Environment: the store fixture's environment checks
//!
//! ## Contract
//!
//! - Declares the categories `Scratch`, `Poison`, `Verify` and `Cosmetic`:
//!   `Scratch` owns the scratch-store helpers, `Poison` the poison transforms
//!   (`Apply`, `Detect`, `Table`, `Check`), `Verify` the baseline checks and
//!   `Cosmetic` the OXC fact extraction.
//! - `Check(StorePath, SourceRoot) -> Result<(), String>`: runs every
//!   environment check over the ingested store fixture - baseline determinism
//!   and provenance, source digests, poison detection on a scratch copy, and
//!   the test-fixture exclusion - returning the first failure.
//! - `Verify::Baseline::Fn`, `Verify::Digests_Match::Fn`,
//!   `Poison::Check::Poison_Store_Row::Fn`,
//!   `Poison::Check::Poison_Source_Byte::Fn`, `Verify::No_Test_Fixtures::Fn`:
//!   the individual checks; the test target calls them one by one.
//! - `Poison::Table::Poison::Struct` and `Poisons()`: the poison table, one row
//!   per poison (`Name`, `Kind`, `Expect`, `Apply`). Adding a poison is one
//!   row, not a new branch in `Check`.
//! - `Poison::Table::Poison_Table::Fn(StorePath, SourceRoot) -> Vec<(String,
//!   String, bool)>`: runs every row over a scratch copy and reports `(Name,
//!   Kind, Passed)`.
//! - Two poison directions: `semantic` poisons MUST be detected (the fixture
//!   changes, the store refuses the write, or an environment check fails);
//!   `cosmetic` poisons MUST leave the extracted fact rows unchanged.
//! - A missing store is `Ok(())` (`NotEvaluated`): the gate does not fail on an
//!   absent store.
//! - `MUST` fail when a tampered store row leaves the fixture text unchanged,
//!   when an empty channel id is accepted, when a duplicate row key is
//!   accepted, when a recorded source digest does not equal the module file,
//!   when provenance does not resolve (missing module or line past the end),
//!   when a truncated store still reads, or when a test path leaks into the
//!   ingested rows.
//!
//! ## Limits
//!
//! - Reads the current store; does not re-run ingestion.
//! - Each poison row copies the store into a scratch directory and removes it
//!   before returning.
//! - `Verify::Digests_Match::Fn` hashes each channel module that carries a
//!   digest.
//! - The cosmetic rows extract command fact rows with OXC from the pinned
//!   `windowActions.ts` module; they do not re-run ingestion.

pub mod Cosmetic;

pub mod Poison;

pub mod Scratch;

pub mod Verify;

/// Run every environment check in order and return the first failure.
pub fn Check(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {

	if !StorePath.exists() {
		return Ok(());
	}

	crate::Fixture::Environment::Verify::Baseline::Fn(StorePath, SourceRoot)?;

	crate::Fixture::Environment::Verify::Digests_Match::Fn(
		StorePath, SourceRoot,
	)?;

	crate::Fixture::Environment::Poison::Check::Poison_Store_Row::Fn(
		StorePath,
	)?;

	crate::Fixture::Environment::Poison::Check::Poison_Source_Byte::Fn(
		StorePath, SourceRoot,
	)?;

	crate::Fixture::Environment::Verify::No_Test_Fixtures::Fn(StorePath)?;

	for (Name, Kind, Passed) in
		crate::Fixture::Environment::Poison::Table::Poison_Table::Fn(
			StorePath, SourceRoot,
		) {
		if !Passed {
			return Err(format!(
				"{Kind} poison `{Name}` did not meet its expected outcome"
			));
		}
	}

	Ok(())
}

use std::path::Path;
