//! # ServiceGraph::WalkFiles: recursively list files with matching extensions
//!
//! ## Contract
//!
//! - `Fn(Directory, Extensions) -> Vec<PathBuf>`: every regular file below
//!   `Directory` whose name ends with one of `Extensions`, in sorted traversal
//!   order. A missing or unreadable directory yields an empty list.
//! - Delegates to the shared `Hosted::Scan::Files` walker (suffix filter, links
//!   followed, unreadable entries skipped); no local recursive walker remains.
//!
//! ## Limits
//!
//! - Sorted traversal makes reports deterministic across file systems.

/// Recursively list files under `Directory` whose name ends with an extension.
pub fn Fn(
	Directory: &std::path::Path,

	Extensions: &[&str],
) -> Vec<std::path::PathBuf> {

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: Extensions,

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Hosted::Scan::Files::Fn(Directory, &Options)
}
