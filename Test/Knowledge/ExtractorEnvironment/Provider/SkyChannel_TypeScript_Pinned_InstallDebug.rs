//! # Test::Knowledge::ExtractorEnvironment::Provider::SkyChannel_TypeScript_Pinned_InstallDebug: The pinned Sky bridge yields its SkyEvent listeners through the event table.

/// The pinned Sky bridge yields its SkyEvent listeners through the event table.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Sky/Source/Function/Sky/Bridge/InstallDebug.ts",
	);

	let Events =
		::DeriveChannel::SkyEvent::Spelled::Fn(&crate::Support::LandRoot::Fn())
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

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
