//! # Test::Knowledge::ExtractorEnvironment::Support::Pinned: Read one pinned Editor module relative to `src/`.

/// Read one pinned Editor module relative to `src/`.
pub(crate) fn Fn(Relative:&str) -> String {
	std::fs::read_to_string(
		crate::Support::Root::Fn()
			.join("../../Dependency/Microsoft/Dependency/Editor/src")
			.join(Relative),
	)
	.expect("the pinned Editor source is readable")
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
