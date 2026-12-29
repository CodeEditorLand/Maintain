//! # Test::Codegen::TransportManifest::Support::Water: The 172/1037/565/3 Water RPC tables.

/// The 172/1037/565/3 Water RPC tables.
pub(crate) fn Fn() -> Extract::Record::WaterRPC::Struct {
	Extract::Entry::WaterRPC::Fn(&crate::Support::Root::Fn())
		.expect("water rpc tables")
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
