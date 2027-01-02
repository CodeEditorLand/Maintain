//! # Test::Validate::Validator::Scan::port_channel_literals_flags_raw_literals_and_skips_tests_and_comments: Port channel literals flags raw literals and skips tests and comments.

/// Port channel literals flags raw literals and skips tests and comments.
#[test]
fn port_channel_literals_flags_raw_literals_and_skips_tests_and_comments() {

	use Check::Port_Channel_Literals::Run;

	let Fixture = Scratch("port-channel");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Endpoint.ts",

		"export const URL = \"ws://127.0.0.1:50051\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Channel.ts",

		"export const Name = \"cocoon:request\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Sample.rs",

		"pub const Port:&str = \"5051\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Clean.ts",

		"export const URL = \"http://example.test\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Comment.ts",

		"// 127.0.0.1:50051 cocoon:request\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Inline.rs",

		"pub fn Clean() {}\n\n#[cfg(test)]\nmod Test {\n\tconst Endpoint:&str = \"127.0.0.1:50052\";\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Test/Case.ts",

		"export const URL = \"ws://127.0.0.1:50053\";\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 3, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Endpoint.ts:1")

				&& Each.contains("port `50051`")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Channel.ts:1")

				&& Each.contains("channel `cocoon:`")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Substrate/Hosted/Source/Sample.rs:1")

				&& Each.contains("port `5051`")
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Clean.ts")

				|| Each.contains("Comment.ts")

				|| Each.contains("Inline.rs")

				|| Each.contains("Case.ts")
		}),

		"{Errors:?}"
	);

	let Clean = Scratch("port-channel-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Clean.ts",

		"export const URL = \"http://example.test\";\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Comment.ts",

		"// 127.0.0.1:50051 cocoon:request\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Test/Case.ts",

		"export const URL = \"ws://127.0.0.1:50053\";\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-raw-port-channel-literals"
	}));

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
