//! # ToolsCore::PruneIncremental::Options::Validate: validate one Options row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Options` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Options`.

/// Validates one cleanup request: Keep keeps at least one incremental session
/// and Budget is non-zero.
pub fn Fn(Body: &Options) -> Result<(), String> {
	if Body.Keep == 0 {
		return Err(String::from(
			"prune options: Keep must keep at least one session",
		));
	}

	if Body.Budget == Some(0) {
		return Err(String::from(
			"prune options: Budget must be non-zero when set",
		));
	}

	Ok(())
}


use super::Struct::Struct as Options;
use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
