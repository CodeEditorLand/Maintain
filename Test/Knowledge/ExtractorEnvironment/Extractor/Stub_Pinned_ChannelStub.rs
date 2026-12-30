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

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
