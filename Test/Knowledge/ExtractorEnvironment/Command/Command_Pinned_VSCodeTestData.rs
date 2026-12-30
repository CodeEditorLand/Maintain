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

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
