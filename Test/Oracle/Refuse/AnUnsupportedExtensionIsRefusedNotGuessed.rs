//! # Test::Oracle::Refuse::AnUnsupportedExtensionIsRefusedNotGuessed: Assert an unsupported extension is refused rather than read as TypeScript.

/// Assert an unsupported extension is refused rather than read as TypeScript.
#[test]
fn Fn() {

	match Oracle::Module::Parse::Fn(
		"",

		"view.vue",

		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a .vue file was read as TypeScript"),

		Err(Cause) => {
			assert!(Cause.contains("unsupported extension"), "{}", Cause)
		},
	}
}

use std::path::Path;

use LibraryMaintain::Oracle;
