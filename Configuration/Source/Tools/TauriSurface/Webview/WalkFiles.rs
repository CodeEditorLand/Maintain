//! # Tools::TauriSurface::Webview::WalkFiles: recursively list files under `Root` with one of `Extensions`, skipping `Skip` directory names and `.test.`/`.spec.` files, in deterministic order through the shared `Hosted::Scan::Files` walker (links followed, errors refused).
//!
//! ## Contract
//!
//! - `Fn`: Recursively list files under `Root` with one of `Extensions`,
//!   skipping `Skip` directory names and `.test.`/`.spec.` files, in
//!   deterministic order through the shared `Hosted::Scan::Files` walker (links
//!   followed, errors refused).
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Recursively list files under `Root` with one of `Extensions`, skipping
/// `Skip` directory names and `.test.`/`.spec.` files, in deterministic order
/// through the shared `Hosted::Scan::Files` walker (links followed, errors
/// refused).
pub(in crate::Tools::TauriSurface) fn Fn(
	Root: &std::path::Path,

	Extensions: &[&str],

	Skip: &[&str],
) -> Result<Vec<std::path::PathBuf>, String> {
	let Skip_File =
		|Name: &str| Name.contains(".test.") || Name.contains(".spec.");

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions,

		Suffixes: &[],

		Skip_Directories: Skip,

		Skip_Directory_Prefix: &[],

		Skip_File: Some(&Skip_File),

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: true,
	};

	Hosted::Scan::Files::Try(Root, &Options)
}
