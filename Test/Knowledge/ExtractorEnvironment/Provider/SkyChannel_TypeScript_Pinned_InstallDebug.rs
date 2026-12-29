//! # Test::Knowledge::ExtractorEnvironment::Provider::SkyChannel_TypeScript_Pinned_InstallDebug: The pinned Sky bridge yields its SkyEvent listeners through the event table.

/// The pinned Sky bridge yields its SkyEvent listeners through the event table.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Sky/Source/Function/Sky/Bridge/InstallDebug.ts",
	);

	let Events =
		LibraryMaintain::Codegen::Sync::Registry::SkyEvent::Spelled::Fn(
			&crate::Support::LandRoot::Fn(),
		)
		.expect("the event table reads");

	let Found = SkyChannelExtract::Listen::TypeScript::Fn(
		&Text,
		"InstallDebug.ts",
		&Events,
	)
	.expect("the Sky module parses");

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://debug/consoleAppend"),
		"the DebugConsoleAppend listener is read (got {} rows)",
		Found.len()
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
