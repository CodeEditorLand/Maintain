//! # Build::Contract::Manifest::Version: the version the manifest states

use super::Struct;

impl Struct {
	/// The version the manifest states.
	pub fn Version(&self) -> &str { &self.Package.Version }
}
