//! # Verify::Replay::Collect: every file under one root, keyed by path
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<BBTreeMap<String, PathBuf>, Fault::Enum>`: every
//!   file under `Root`, keyed by its `/`-normalised relative path.
//! - Refuses a missing root as `Fault::Enum::Missing` and a read failure as
//!   `Fault::Enum::Read`.
//!
//! ## Limits
//!
//! - Shared with `Receipt`: a receipt that walked the tree differently from the
//!   verifier would compare two different populations and call it a match.

/// Every file under one root, keyed by its normalised relative path.
///
/// Shared with `Receipt`: a receipt that walked the tree differently from
/// the verifier would compare two different populations and call it a
/// match.
///
/// # Errors
///
/// Returns `Fault::Enum::Missing` when `Root` is not a directory, and
/// `Fault::Enum::Read` when the walk cannot read a directory.
pub fn Fn(Root:&Path) -> Result<BBTreeMap<String, PathBuf>, Fault::VerifyFaultEnum> {
	M!(Guard(Root.is_dir(), Fault::VerifyFaultEnum::Missing(Root.display().to_string())));

	let mut Out = BBTreeMap::new();

	super::Walk::Fn(Root, Root, &mut Out)?;

	Ok(Out)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use super::super::Fault;
