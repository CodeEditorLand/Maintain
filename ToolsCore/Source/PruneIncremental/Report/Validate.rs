//! # ToolsCore::PruneIncremental::Report::Validate: validate one Report row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Report` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Report`.

/// Validates one cleanup report: schema, operation and the
/// candidate/selected/removed ordering invariants.
pub fn Fn(Body: &Report) -> Result<(), String> {
	if Body.Schema.trim().is_empty() || Body.Operation.trim().is_empty() {
		return Err(String::from(
			"prune report: Schema and Operation are required",
		));
	}

	if Body.SelectedCount > Body.CandidateCount
		|| Body.Removed > Body.SelectedCount
		|| Body.SelectedBytes > Body.CandidateBytes
		|| Body.RemovedBytes > Body.SelectedBytes
	{
		return Err(String::from(
			"prune report: counts must satisfy removed <= selected <= candidates",
		));
	}

	for Section in &Body.Sections {
		Validate_Section_Report(Section)?;
	}

	Ok(())
}


use super::Struct::Struct as Report;
use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
