
//! # Eliminate::Process::Collect: the files the matcher selects
//!
//! ## What this is
//!
//! The candidate list: a single file is its own answer, and a directory is
//! walked without following links, keeping only regular files whose path
//! relative to the root matches.
//!
//! ## Why it exists
//!
//! The relative path is what the glob is written against, so the strip is
//! the whole rule. Symlinks are not followed because a linked tree can be
//! walked twice or cycle.
//!
//! ## What it refuses
//!
//! - A followed link: the walk stays inside the root.
//! - A directory in the list: only regular files are kept.
//! - A path outside the glob: the matcher decides.

use std::path::{Path, PathBuf};

use globset::GlobSet;
use walkdir::WalkDir;

/// Every file under `Root` that the matcher selects.
pub(super) fn Fn(Root:&Path, Matcher:&GlobSet) -> Vec<PathBuf> {
	match Root.is_file() {
		true => return vec![Root.to_path_buf()],

		false => {}
	}

	WalkDir::new(Root)
		.follow_links(false)
		.into_iter()
		.filter_map(|Entry| Entry.ok())
		.filter(|Entry| Entry.file_type().is_file())
		.filter(|Entry| {
			let RelativePath =
				Entry.path().strip_prefix(Root).unwrap_or(Entry.path());

			Matcher.is_match(RelativePath)
		})
		.map(|Entry| Entry.path().to_path_buf())
		.collect()
}
