//! # Test::Oracle::Support::Read: Run the Oracle over `src/protocol.ts` and return the report, panicking on

/// Run the Oracle over `src/protocol.ts` and return the report, panicking on
/// refusal.
pub(crate) fn Fn(Text:&str) -> Oracle::Record::Report::Struct {

	match Oracle::Module::Parse::Fn(
		Text,

		"src/protocol.ts",

		"0123456789012345678901234567890123456789",
	) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	}
}

use std::path::Path;

use LibraryMaintain::Oracle;
