//! # Build::Contract::Manifest::Version: the version the manifest states

impl Struct {

	/// The version the manifest states.
	pub fn Version(&self) -> &str { &self.Package.Version }
}

use super::Struct;
