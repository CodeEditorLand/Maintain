//! # Test::Knowledge::ExtractorEnvironment::Extractor::Channel_Tuple_And_Test_Module_Calls_Are_Not_Read: Derive::Channel::Extract::Call Limits: it descends only into `Item::Fn` and

/// Derive::Channel::Extract::Call Limits: it descends only into `Item::Fn` and
/// `Item::Impl` methods and does not walk tuple expressions or nested modules.
/// A synthetic module shows the direct call is read while the tuple-returning
/// helper and the nested test module's calls would be read once walked.
#[test]
#[ignore = "Derive::Channel::Extract Limits: tuple expressions and nested modules are not walked"]
fn Fn() {

	let Calls = ChannelExtract::Call::Fn(
		concat!(
			"fn Open() {\n",

			"	let _ = SkyEvent::Enum::DocumentsOpen.AsStr();\n",

			"}\n",

			"fn AlreadyOpenEvent() -> (&'static str, Value) {\n",

			"	(\"x\", SkyEvent::Enum::WindowShowTextDocument.AsStr())\n",

			"}\n",

			"#[cfg(test)]\n",

			"mod Test {\n",

			"	fn Run() {\n",

			"		let _ = SkyEvent::Enum::WindowShowTextDocument.AsStr();\n",

			"	}\n",

			"}\n",
		),

		"Fixture.rs",
	)
	.expect("the fixture parses");

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "Open" && Each.Variant == "DocumentsOpen"
		}),

		"the direct call is read"
	);

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "AlreadyOpenEvent"
				&& Each.Variant == "WindowShowTextDocument"
		}),

		"the tuple-returning helper's call would be read once tuple \
		 expressions are walked"
	);

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "Run" && Each.Variant == "WindowShowTextDocument"
		}),

		"the nested test module's call would be read once modules are walked"
	);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Channel::Extract as ChannelExtract,
	Command::Extract as CommandExtract,
	Define::Extract as DefineExtract,
	Diff::Extract as DiffExtract,
	Discard::Extract as DiscardExtract,
	Handler::Extract as HandlerExtract,
	Registration::Extract as RegistrationExtract,
	Runtime::{Extract as RuntimeExtract, Resolve},
	SkyChannel::Extract as SkyChannelExtract,
	Stub::Extract as StubExtract,
	Track::{Extract as TrackExtract, Project::Predicate},
};
