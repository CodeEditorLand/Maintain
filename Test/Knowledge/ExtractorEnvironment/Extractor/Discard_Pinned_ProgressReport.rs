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
