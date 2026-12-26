//! # Test::Oracle::Refuse::ASourceThatDoesNotParseIsRefused: Assert an unparseable source is refused with a parse diagnostic message.

/// Assert an unparseable source is refused with a parse diagnostic message.
#[test]
fn Fn() {

	match Oracle::Module::Parse::Fn(
		"const = ;",

		"broken.ts",

		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("an unparseable source produced a report"),

		Err(Cause) => assert!(Cause.contains("parse diagnostics"), "{}", Cause),
	}
}

use std::path::Path;

use LibraryMaintain::Oracle;
