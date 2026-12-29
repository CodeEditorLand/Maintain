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
