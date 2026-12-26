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
