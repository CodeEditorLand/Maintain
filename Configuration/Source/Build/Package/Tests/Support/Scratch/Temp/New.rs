//! # Build::Package::Tests::Support::Scratch::Temp::New: create one unique scratch directory

impl Struct {
	/// Create one unique scratch directory for a package fixture.
	pub(crate) fn New(Name: &str) -> Self {
		Self {
			Path: TestSupport::Scratch::Unique_Dir::Fn("land-package", Name),
		}
	}
}

use super::Struct;
