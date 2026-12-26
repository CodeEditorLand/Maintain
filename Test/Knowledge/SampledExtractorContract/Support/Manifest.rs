//! # Test::Knowledge::SampledExtractorContract::Support::Manifest: Write the manifest to `Target/ExtractorSample.json`.

/// Write the manifest to `Target/ExtractorSample.json`.
pub(crate) fn Fn(Value:&serde_json::Value) {

	let At = crate::Support::LandRoot::Fn().join("Target/ExtractorSample.json");

	if let Some(Dir) = At.parent() {
		let _ = std::fs::create_dir_all(Dir);
	}

	let _ = std::fs::write(
		&At,

		serde_json::to_string_pretty(Value).unwrap_or_default(),
	);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
