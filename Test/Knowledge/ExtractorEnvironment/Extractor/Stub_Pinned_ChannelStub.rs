//! # Test::Knowledge::ExtractorEnvironment::Extractor::Stub_Pinned_ChannelStub: The pinned stub table is empty and accepted.

/// The pinned stub table is empty and accepted.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Common/Configuration/Source/Workbench/IPC/ChannelStub/Table.rs",
	);

	let Rows = StubExtract::Fn::Fn(&Text, "ChannelStub/Table.rs")
		.expect("the stub table parses");

	assert!(
		Rows.is_empty(),
		"the authored stub table is empty (got {})",
		Rows.len()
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
