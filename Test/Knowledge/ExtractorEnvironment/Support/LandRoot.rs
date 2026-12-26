//! # Test::Knowledge::ExtractorEnvironment::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {

	crate::Support::Root::Fn()
		.parent()
		.and_then(|Each| Each.parent())
		.expect("land root")
		.to_path_buf()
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
