//! # Test::Knowledge::ExtractorEnvironment::Extractor::Define_Pinned_DefineRs: The pinned Common define table yields its rows.

/// The pinned Common define table yields its rows.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
	);

	let Rows =
		DefineExtract::Fn::Fn(&Text, "Define/Table.rs")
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
