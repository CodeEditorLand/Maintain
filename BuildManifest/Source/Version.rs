//! # BuildManifest::Version: the version the manifest states

impl BuildManifest {

	/// The version the manifest states.
	pub fn Version(&self) -> &str { &self.Package.Version }
}

use super::BuildManifest;
