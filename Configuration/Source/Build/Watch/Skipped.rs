//! # Build::Watch::Skipped: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Skipped` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Whether `Path` is a generated or metadata output the loop never treats as
/// an input.
pub fn Fn(Path: &str) -> bool {
	let Normalized = Hosted::Path::Slash::Fn(Path);

	let Trimmed = Normalized.trim_start_matches("./").trim_start_matches('/');

	if Trimmed.is_empty() {
		return true;
	}

	if Trimmed.split('/').any(|Each| Each == ".git") {
		return true;
	}

	if Hosted::Watch::Ignore::Default(std::path::Path::new(Trimmed)) {
		return true;
	}

	if Common::Profile::Layout::Build::StoreFile::Is_Selector(Trimmed) {
		return true;
	}

	if Trimmed
		.strip_prefix(Common::Profile::Layout::Build::GeneratedDirectory::Const)
		.is_some_and(|Rest| Rest.starts_with('/'))
	{
		return true;
	}

	if let Some(Rest) = Trimmed.strip_prefix("Element/") {
		if Rest.split('/').any(|Each| Each == "Generated") {
			return true;
		}

		if Rest.contains("Documentation/Rust/") {
			return true;
		}
	}

	false
}


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
