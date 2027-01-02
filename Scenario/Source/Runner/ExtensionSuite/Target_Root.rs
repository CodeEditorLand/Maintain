//! # Scenario::Runner::ExtensionSuite::Target_Root: The staging root of a Rest test manifest (`<Target>/out/vs/land-test/manifest.json`).
//!
//! ## Contract
//!
//! - `Fn`: The staging root of a Rest test manifest
//!   (`<Target>/out/vs/land-test/manifest.json`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::ExtensionSuite`; the parent module owns the
//!   shared contract.

/// The staging root of a Rest test manifest
/// (`<Target>/out/vs/land-test/manifest.json`).
pub fn Fn(Manifest: &Path) -> PathBuf {
	let Directory = Manifest.parent().unwrap_or_else(|| Path::new("."));

	Directory
		.parent()
		.and_then(|Vs| Vs.parent())
		.and_then(|Out| Out.parent())
		.unwrap_or(Directory)
		.to_path_buf()
}

use std::path::Path;
use std::path::PathBuf;
