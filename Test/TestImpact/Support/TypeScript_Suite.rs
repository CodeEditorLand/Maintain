//! # Test::TestImpact::Support::TypeScript_Suite: TypeScript suite row for the Common package.

/// TypeScript suite row for the Common package.
pub(crate) fn Fn(Name: &str, Path: &str) -> Suite {
	Suite {
		Kind: Kind::TypeScript,

		Name: Name.to_string(),

		Path: Path.to_string(),

		Package: String::from("Element/Common"),

		Package_Name: String::new(),

		Target: String::new(),

		Filters: Vec::new(),

		Negative_Controls: false,

		Reasons: Vec::new(),
	}
}

use LibraryMaintain::Test::Impact::{Kind, Suite};
