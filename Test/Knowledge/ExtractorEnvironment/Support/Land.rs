//! # Test::Knowledge::ExtractorEnvironment::Support::Land: Read one Land module relative to the Land root.

/// Read one Land module relative to the Land root.
pub(crate) fn Fn(Relative:&str) -> String {

	std::fs::read_to_string(crate::Support::LandRoot::Fn().join(Relative))
		.expect("the pinned Land source is readable")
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
