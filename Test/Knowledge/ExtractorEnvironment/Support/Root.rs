//! # Test::Knowledge::ExtractorEnvironment::Support::Root: The crate root (`Element/Maintain`).

/// The crate root (`Element/Maintain`).
pub(crate) fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

use std::path::PathBuf;
use Derive::Channel::Extract as ChannelExtract;
use Derive::Command::Extract as CommandExtract;
use Derive::Define::Extract as DefineExtract;
use Derive::Diff::Extract as DiffExtract;
use Derive::Discard::Extract as DiscardExtract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::Registration::Extract as RegistrationExtract;
use Derive::Runtime::Extract as RuntimeExtract;
use Derive::Runtime::Resolve;
use Derive::SkyChannel::Extract as SkyChannelExtract;
use Derive::Stub::Extract as StubExtract;
use Derive::Track::Extract as TrackExtract;
use Derive::Track::Project::Predicate;
