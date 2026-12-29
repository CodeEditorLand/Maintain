//! # Test::Codegen::TransportManifest::Support::Protocol: The derived 172/1037/565/3 protocol tables.

/// The derived 172/1037/565/3 protocol tables.
pub(crate) fn Fn() -> Extract::Record::Protocol::Struct {
	Extract::Entry::Protocol::Fn(&crate::Support::Root::Fn())
		.expect("derived protocol rows")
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
use ::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use Derive::Transport;
use Derive::Transport::Extract;
use Derive::Transport::Policy;
use Derive::Transport::Project;

