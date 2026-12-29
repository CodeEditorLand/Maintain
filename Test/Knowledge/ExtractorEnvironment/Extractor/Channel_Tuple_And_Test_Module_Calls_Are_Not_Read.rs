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
use Derive::Channel::Extract as ChannelExtract;
use Derive::Command::Extract as CommandExtract;
use Derive::Define::Extract as DefineExtract;
use Derive::Diff::Extract as DiffExtract;
use Derive::Discard::Extract as DiscardExtract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::Registration::Extract as RegistrationExtract;
use LibraryMaintain::Derive::Runtime::Extract as RuntimeExtract;
use LibraryMaintain::Derive::Runtime::Resolve;
use Derive::SkyChannel::Extract as SkyChannelExtract;
use Derive::Stub::Extract as StubExtract;
use LibraryMaintain::Derive::Track::Extract as TrackExtract;
use LibraryMaintain::Derive::Track::Project::Predicate;
