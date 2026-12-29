//! # Test::Knowledge::ExtractorEnvironment::Extractor::Define_Pinned_DefineRs: The pinned Common define table yields its rows.

/// The pinned Common define table yields its rows.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
	);

	let Rows = DefineExtract::Fn::Fn(&Text, "Define/Table.rs")
		.expect("the table is extracted");

	assert!(
		Rows.iter().any(|Each| {
			Each.Define == "__DEV__"
				&& Each.Env == "NODE_ENV"
				&& Each.Kind == "Dev"
		}),
		"the __DEV__ row is read"
	);

	assert!(Rows.len() >= 3, "the whole table is read (got {})", Rows.len());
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
