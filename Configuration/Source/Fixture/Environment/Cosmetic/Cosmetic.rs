//! # LibraryMaintain::Fixture::Environment::Cosmetic::Cosmetic: apply one cosmetic transform and compare extracted facts
//!
//! ## Contract
//!
//! - `Fn(<SourceRoot>, <Label>, <Transform>) -> Result<(), String>`: extracts
//!   the pinned module's command fact rows, applies `Transform` to its text,
//!   and requires the extracted rows to stay equal.
//!
//! ## Limits
//!
//! - Reads only the pinned `windowActions.ts` module; does not re-run
//!   ingestion.

mod Pinned;

/// Apply one cosmetic transform and require the extracted fact rows to match.
pub fn Fn(
	SourceRoot:&Path,

	Label:&str,

	Transform:impl FnOnce(&str) -> String,
) -> Result<(), String> {

	let Text =
		std::fs::read_to_string(SourceRoot.join(
			crate::Fixture::Environment::Cosmetic::Cosmetic::Pinned::Const,
		))
		.map_err(|Each| format!("pinned module read: {Each}"))?;

	let Baseline = Extract::Fn(&Text);

	if Baseline.is_empty() {
		return Err(format!(
			"{Label}: the pinned module extracts no fact rows"
		));
	}

	if Extract::Fn(&Transform(&Text)) != Baseline {
		return Err(format!(
			"{Label}: a cosmetic poison changed the extracted fact rows"
		));
	}

	Ok(())
}

use std::path::Path;

use super::Extract;
