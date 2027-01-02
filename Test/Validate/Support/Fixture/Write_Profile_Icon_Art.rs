//! # Test::Validate::Support::Fixture::Write_Profile_Icon_Art: Write the profile icon fixture SVGs.

/// Write the profile icon fixture SVGs.
pub(crate) fn Fn(Root:&std::path::Path) {

	Write_Fixture(Root, "Element/Mountain/app-icon.svg", "<svg></svg>\n");

	Write_Fixture(
		Root,

		"Element/Mountain/app-icon-reactor.svg",

		"<svg></svg>\n",
	);
}

use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
