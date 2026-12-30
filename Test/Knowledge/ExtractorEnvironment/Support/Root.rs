//! # Test::Knowledge::ExtractorEnvironment::Support::Root: The crate root (`Element/Maintain`).

/// The crate root (`Element/Maintain`).
pub(crate) fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Handler::Extract as HandlerExtract, SkyChannel::Extract as SkyChannelExtract, Stub::Extract as StubExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
