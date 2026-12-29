//! # Test::Codegen::TransportManifest::Support::Handlers: The 287 HandlerRegistry rows.

/// The 287 HandlerRegistry rows.
pub(crate) fn Fn() -> Vec<Extract::Record::Handler::Struct> {
	Extract::Entry::Handlers::Fn(&crate::Support::Root::Fn())
		.expect("handler rows")
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use Derive::Transport;
use Derive::Transport::Extract;
use Derive::Transport::Policy;
use Derive::Transport::Project;
