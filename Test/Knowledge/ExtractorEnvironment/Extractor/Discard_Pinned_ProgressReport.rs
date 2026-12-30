//! # Test::Knowledge::ExtractorEnvironment::Extractor::Discard_Pinned_ProgressReport: The pinned discard ack yields its reason.

/// The pinned discard ack yields its reason.
#[test]
fn Fn() {
	let Relative = "Element/Mountain/Configuration/Source/IPC/\
	                WindServiceHandlers/Editor/UI/Progress/ProgressReport.rs";

	let Text = crate::Support::Land::Fn(Relative);

	let Rows = DiscardExtract::Fn::Fn(&Text, Relative)
		.expect("the pinned file parses");

	assert!(
		Rows.iter().any(|Each| Each.Reason == "UI:ProgressReport"),
		"the ack reason is read: {Rows:?}"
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
