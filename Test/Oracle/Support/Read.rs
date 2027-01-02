//! # Test::Oracle::Support::Read: run the Oracle over `src/protocol.ts` and return the report, panicking on refusal

/// Run the Oracle over `src/protocol.ts` and return the report, panicking on
/// refusal.
pub(crate) fn Fn(Text: &str) -> Oracle::Record::Report::RecordReportRow {
	match Oracle::Module::Parse::Fn(
		Text,
		"src/protocol.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	}
}

use Oracle;
