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
