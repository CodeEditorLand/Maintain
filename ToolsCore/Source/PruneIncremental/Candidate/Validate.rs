//! # ToolsCore::PruneIncremental::Candidate::Validate: validate one Candidate row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Candidate` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Candidate`.

/// Validates one cleanup candidate: Kind, Name and Path are required and a
/// removed candidate was selected.
pub fn Fn(Body: &Candidate) -> Result<(), String> {
	if Body.Kind.trim().is_empty()
		|| Body.Name.trim().is_empty()
		|| Body.Path.trim().is_empty()
	{
		return Err(format!(
			"prune candidate `{}`: Kind, Name and Path are required",
			Body.Name
		));
	}

	if Body.Removed && !Body.Selected {
		return Err(format!(
			"prune candidate `{}`: Removed requires Selected",
			Body.Name
		));
	}

	Ok(())
}


use super::Struct::Struct as Candidate;
use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
