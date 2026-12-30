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

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
