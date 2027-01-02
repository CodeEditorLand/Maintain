//! # Tools::TauriSurface::Permission::TOMLFiles: every `.toml` file below `Directory`, sorted by path, matching Tauri's recursive `permissions/**/*` app-permission discovery.
//!
//! ## Contract
//!
//! - `Fn`: Every `.toml` file below `Directory`, sorted by path, matching
//!   Tauri's recursive `permissions/**/*` app-permission discovery.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Every `.toml` file below `Directory`, sorted by path, matching Tauri's
/// recursive `permissions/**/*` app-permission discovery.
pub(in crate::Tools::TauriSurface) fn Fn(
	Directory: &std::path::Path,
) -> Vec<std::path::PathBuf> {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["toml"],

		Suffixes: &[],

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
