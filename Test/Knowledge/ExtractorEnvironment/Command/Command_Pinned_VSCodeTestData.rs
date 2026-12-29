//! # Test::Knowledge::ExtractorEnvironment::Command::Command_Pinned_VSCodeTestData: VS Code's own command test data feeds the extractor: the ids its

/// VS Code's own command test data feeds the extractor: the ids its
/// `commands.test.ts` registers are read from the pinned test module.
#[test]
#[ignore = "Derive::Command::Extract Limits: calls inside function bodies (VS Code test() callbacks) are not read"]
fn Fn() {
	let Text = crate::Support::Pinned::Fn(
		"vs/platform/commands/test/common/commands.test.ts",
	);

	let Found = CommandExtract::Fn::Fn(&Text, "commands.test.ts")
		.expect("the pinned test module is extracted");

	let IDs:Vec<&str> = Found
		.Registration
		.iter()
		.filter(|Each| Each.Kind == "Command")
		.map(|Each| Each.Command.as_str())
		.collect();

	for Expected in ["foo", "test", "test2"] {
		assert!(
			IDs.contains(&Expected),
			"VS Code test-data command `{Expected}` is read (got {IDs:?})"
		);
	}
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
