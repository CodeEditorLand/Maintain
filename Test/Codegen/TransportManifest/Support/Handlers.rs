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
use LibraryMaintain::Build::Contract::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use LibraryMaintain::Derive::Transport;
use LibraryMaintain::Derive::Transport::Extract;
use LibraryMaintain::Derive::Transport::Policy;
use LibraryMaintain::Derive::Transport::Project;
