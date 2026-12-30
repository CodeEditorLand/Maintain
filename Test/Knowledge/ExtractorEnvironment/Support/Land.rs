//! # Test::Knowledge::ExtractorEnvironment::Support::Land: Read one Land module relative to the Land root.

/// Read one Land module relative to the Land root.
pub(crate) fn Fn(Relative:&str) -> String {
	std::fs::read_to_string(crate::Support::LandRoot::Fn().join(Relative))
		.expect("the pinned Land source is readable")
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
