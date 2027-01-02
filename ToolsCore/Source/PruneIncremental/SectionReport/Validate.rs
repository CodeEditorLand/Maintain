//! # ToolsCore::PruneIncremental::SectionReport::Validate: validate one SectionReport row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Section_Report` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `SectionReport`.

/// Validates one section report: Kind and Path are required and
/// selected/removed counts never exceed candidates.
pub fn Fn(Body: &SectionReport) -> Result<(), String> {
	if Body.Kind.trim().is_empty() || Body.Path.trim().is_empty() {
		return Err(String::from("prune section: Kind and Path are required"));
	}

	if Body.SelectedCount > Body.CandidateCount
		|| Body.Removed > Body.SelectedCount
		|| Body.SelectedBytes > Body.CandidateBytes
		|| Body.RemovedBytes > Body.SelectedBytes
	{
		return Err(format!(
			"prune section `{}`: counts must satisfy removed <= selected <= candidates",
			Body.Kind
		));
	}

	for Candidate in &Body.Candidates {
		Validate_Candidate(Candidate)?;
	}

	Ok(())
}


use super::Struct::Struct as SectionReport;
use super::super::Candidate::Struct as Candidate;
use super::super::Candidate::Validate::Fn as Validate_Candidate;
use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
