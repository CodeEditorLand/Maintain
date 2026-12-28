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
